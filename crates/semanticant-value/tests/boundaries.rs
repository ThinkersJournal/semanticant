#![allow(missing_docs)]
//! Boundary tests that pin behaviour found unpinned by the whole-crate mutation run (docs/MUTATION-semanticant-value.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance, Reason, Span};
use semanticant_pack::{Pack, sha256_hex};
use semanticant_value::*;
use std::collections::HashMap;
use std::path::PathBuf;

fn open(name: &str) -> Pack {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs/en")
        .join(name);
    Pack::open(&dir).unwrap_or_else(|e| panic!("{name}: {e}"))
}
fn cal() -> CalendarRules {
    CalendarRules::from_pack(&open("calendar")).unwrap()
}
fn one_date(t: &str) -> (Option<i32>, Option<u8>, Option<u8>, usize, usize) {
    let d = parse_dates(t, &cal());
    assert_eq!(d.len(), 1, "{t}");
    let r = d[0].readings[0].value;
    (r.year, r.month, r.day, d[0].span.start(), d[0].span.end())
}

#[test]
fn month_first_dates_have_exact_spans() {
    assert_eq!(
        one_date("March 3rd, 2026 ok"),
        (Some(2026), Some(3), Some(3), 0, 15)
    );
    assert_eq!(
        one_date("March 3, 2026 ok"),
        (Some(2026), Some(3), Some(3), 0, 13)
    );
    assert_eq!(
        one_date("March 3 2026 ok"),
        (Some(2026), Some(3), Some(3), 0, 12)
    );
    // a word that is not an ordinal suffix is not skipped, and is not a year
    assert_eq!(one_date("March 3 foo"), (None, Some(3), Some(3), 0, 7));
    assert_eq!(one_date("March 3rd foo"), (None, Some(3), Some(3), 0, 9));
}

#[test]
fn day_first_dates_do_not_skip_non_ordinals() {
    let d = parse_dates("3 foo March", &cal());
    assert!(
        d.iter()
            .all(|m| m.readings.iter().all(|r| r.value.day != Some(3)))
    );
    assert_eq!(
        one_date("3rd March 2026 ok"),
        (Some(2026), Some(3), Some(3), 0, 14)
    );
}

#[test]
fn iso_dates_have_exact_spans_and_need_one_separator() {
    assert_eq!(
        one_date("2026-03-05 and"),
        (Some(2026), Some(3), Some(5), 0, 10)
    );
    // mixed separators: only the year and month are read, not a day
    assert_eq!(one_date("2026-03/05"), (Some(2026), Some(3), None, 0, 7));
}

#[test]
fn times_read_seconds_and_stop_where_they_end() {
    let t = parse_times("at 10:30:45 sharp", &cal());
    assert_eq!(t.len(), 1);
    let v = t[0].value.value;
    assert_eq!((v.hour, v.minute, v.second), (10, 30, 45));
    assert_eq!((t[0].value.span.start(), t[0].value.span.end()), (3, 11));
    // a following number is not seconds
    let t = parse_times("10:30 12", &cal());
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].value.value.second, 0);
    assert_eq!(t[0].value.span.end(), 5);
    // seconds need a two-digit field
    let t = parse_times("10:30:4", &cal());
    assert_eq!(t[0].value.value.second, 0);
    assert_eq!(t[0].value.span.end(), 5);
}

#[test]
fn meridiem_must_be_close_to_the_hour() {
    let t = parse_times("5 pm", &cal());
    assert_eq!((t[0].value.value.hour, t[0].value.span.end()), (17, 4));
    assert!(parse_times("5          pm", &cal()).is_empty());
}

#[test]
fn numbers_do_not_chain_across_rules() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let vals = |t: &str| -> Vec<String> {
        parse_numbers(t, &nr)
            .iter()
            .map(|v| v.value.value.to_string())
            .collect()
    };
    assert!(!vals("twenty ten").contains(&"30".to_string()));
    assert!(!vals("one hundred hundred").contains(&"10000".to_string()));
    assert_eq!(vals("one hundred and five"), vec!["105"]);
}

#[test]
fn error_messages_name_the_problem() {
    assert_eq!(
        ValueError::MissingFile("months.tsv").to_string(),
        "pack does not list months.tsv"
    );
    assert_eq!(ConvertError::Overflow.to_string(), "result out of range");
    assert_eq!(
        ConvertError::DimensionMismatch("kg".into(), "m".into()).to_string(),
        "cannot convert kg to m"
    );
}

fn pack(kind: &str, files: &[(&str, &str)]) -> Pack {
    let m = Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: kind.into(),
        schema: SCHEMA_VERSION,
        lang: Some(LangTag::parse("en").unwrap()),
        provenance: Provenance {
            source: "test".into(),
            licence: "MIT".into(),
            credit: "t".into(),
            url: None,
            retrieved: None,
        },
        files: files
            .iter()
            .map(|(n, b)| FileEntry {
                name: (*n).into(),
                sha256: Sha256Hex::parse(&sha256_hex(b.as_bytes())).unwrap(),
            })
            .collect(),
    };
    let data: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(n, b)| ((*n).to_string(), b.as_bytes().to_vec()))
        .collect();
    Pack::from_parts(m, data).unwrap()
}

#[test]
fn every_reason_of_a_date_points_at_the_whole_match() {
    for t in [
        "March 3rd, 2026 ok",
        "3rd March 2026 ok",
        "2026-03-05 and",
        "3/5/2026 x",
    ] {
        let d = parse_dates(t, &cal());
        assert_eq!(d.len(), 1, "{t}");
        for r in &d[0].readings {
            assert!(!r.reasons.is_empty(), "{t}");
            for reason in &r.reasons {
                let sp = reason.span.expect("a date reason carries a span");
                assert_eq!(
                    (sp.start(), sp.end()),
                    (d[0].span.start(), d[0].span.end()),
                    "{t}"
                );
            }
        }
    }
}

#[test]
fn a_word_glued_to_the_day_is_not_an_ordinal() {
    let d = parse_dates("3xyz March 2026", &cal());
    assert!(
        d.iter()
            .all(|m| m.readings.iter().all(|r| r.value.day != Some(3)))
    );
    assert_eq!(one_date("March 3xyz 2026"), (None, Some(3), Some(3), 0, 7));
}

#[test]
fn a_meridiem_far_after_a_wide_gap_is_not_read() {
    let text = "at the hour of the day five 5          pm";
    assert!(parse_times(text, &cal()).is_empty(), "{text}");
}

#[test]
fn a_decimal_point_needs_a_digit_after_it() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let n = parse_numbers("3. apples", &nr);
    assert_eq!(n.len(), 1);
    assert_eq!((n[0].value.span.start(), n[0].value.span.end()), (0, 1));
    assert_eq!(n[0].value.value.to_string(), "3");
    let n = parse_numbers("3.x apples", &nr);
    assert_eq!(n[0].value.span.end(), 1);
}

#[test]
fn zero_after_tens_and_a_repeated_scale_do_not_combine() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let vals = |t: &str| -> Vec<String> {
        parse_numbers(t, &nr)
            .iter()
            .map(|v| v.value.value.to_string())
            .collect()
    };
    assert_eq!(vals("twenty zero"), vec!["20", "0"]);
    assert!(!vals("one thousand thousand").contains(&"1000000".to_string()));
    assert_eq!(vals("twenty one"), vec!["21"]);
}

#[test]
fn a_unit_word_must_be_below_twenty() {
    let bad = pack("number-words", &[("words.tsv", "twenty\tunit\t20\n")]);
    assert!(NumberRules::from_pack(&bad, '.', &[',']).is_err());
    let ok = pack("number-words", &[("words.tsv", "nineteen\tunit\t19\n")]);
    assert!(NumberRules::from_pack(&ok, '.', &[',']).is_ok());
}

#[test]
fn a_numeric_date_is_found_after_other_words() {
    let (y, _, _, start, end) = one_date("on the 1/2/2026 ok");
    assert_eq!(y, Some(2026));
    assert_eq!((start, end), (7, 15));
}

#[test]
fn a_scale_word_cannot_repeat_inside_one_number() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let vals: Vec<String> = parse_numbers("one thousand one thousand", &nr)
        .iter()
        .map(|v| v.value.value.to_string())
        .collect();
    assert!(!vals.contains(&"2000".to_string()), "{vals:?}");
}

/// Every reason of a found time, number or quantity points at the span the verdict found
/// (hand breaks B8-B11 of the Reason::span pass at 254d64d survived without this).
#[test]
fn every_reason_of_a_found_value_points_at_its_span() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let ut = UnitTable::from_pack(&open("units")).unwrap();
    let want = |s: Span, r: &Reason, what: &str| {
        let b = r
            .span
            .unwrap_or_else(|| panic!("{what}: reason has no span"));
        assert_eq!((b.start(), b.end()), (s.start(), s.end()), "{what}");
    };
    for t in ["at 10:30:45 sharp", "at 7pm sharp", "at 14:05 sharp"] {
        let v = parse_times(t, &cal());
        assert_eq!(v.len(), 1, "{t}");
        assert!(!v[0].reasons.is_empty(), "{t}");
        for r in &v[0].reasons {
            want(v[0].value.span, r, t);
        }
    }
    for t in ["pay 1,250 now", "one hundred and twenty-three apples"] {
        let v = parse_numbers(t, &nr);
        assert_eq!(v.len(), 1, "{t}");
        assert!(!v[0].reasons.is_empty(), "{t}");
        for r in &v[0].reasons {
            want(v[0].value.span, r, t);
        }
    }
    let q = parse_quantities("walk 3 miles", &nr, &ut);
    assert_eq!(q.len(), 1);
    assert!(!q[0].reasons.is_empty());
    for r in &q[0].reasons {
        want(q[0].value.span, r, "walk 3 miles");
    }
}

#[test]
fn a_spelled_number_beyond_decimal_range_is_skipped_and_does_not_panic() {
    use semanticant_value::{NumberRules, WordKind, parse_numbers};
    let r = NumberRules::new('.', &[','])
        .with_word("big", WordKind::Unit(u32::MAX))
        .with_word("huge", WordKind::Scale(u64::MAX))
        .with_word("vast", WordKind::Scale(u64::MAX - 1));
    assert_eq!(parse_numbers("big huge", &r).len(), 1);
    assert!(parse_numbers("big huge big vast", &r).is_empty());
}

#[test]
fn no_time_from_13_05_pm() {
    assert!(parse_times("13:05 pm", &cal()).is_empty());
}

#[test]
fn no_time_from_24_10_30() {
    assert!(parse_times("24:10:30", &cal()).is_empty());
}

#[test]
fn no_time_from_10_75_30() {
    assert!(parse_times("10:75:30", &cal()).is_empty());
}

#[test]
fn no_time_from_13_05pm_without_a_space() {
    assert!(parse_times("13:05pm", &cal()).is_empty());
}
