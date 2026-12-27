#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_pack::Pack;
use semanticant_value::*;
use std::path::PathBuf;

fn open(name: &str) -> Pack {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs/en")
        .join(name);
    Pack::open(&dir).unwrap_or_else(|e| panic!("{name}: {e}"))
}
fn is_send_sync<T: Send + Sync>() {}

#[test]
fn the_rules_and_table_types_are_send_and_sync() {
    is_send_sync::<NumberRules>();
    is_send_sync::<UnitTable>();
    is_send_sync::<CalendarRules>();
}

#[test]
fn a_quantity_span_covers_the_number_and_its_unit() {
    let table = UnitTable::from_pack(&open("units")).unwrap();
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    for (text, end) in [("5 km", 4), ("5km", 3), ("ran 12 km far", 9)] {
        let q = parse_quantities(text, &nr, &table);
        assert_eq!(q.len(), 1, "{text}");
        let start = text.find(|c: char| c.is_ascii_digit()).unwrap();
        assert_eq!(
            (q[0].value.span.start(), q[0].value.span.end()),
            (start, end),
            "{text}"
        );
        assert_eq!(&text[start..end], text[start..end].trim());
    }
}

#[test]
fn a_digit_span_includes_its_sign_and_a_sign_after_an_alphanumeric_is_not_taken() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let one = |t: &str| {
        let n = parse_numbers(t, &nr);
        assert_eq!(n.len(), 1, "{t}");
        (
            n[0].value.value.to_string(),
            n[0].value.span.start(),
            n[0].value.span.end(),
        )
    };
    assert_eq!(one("-5"), ("-5".into(), 0, 2));
    assert_eq!(one("+5"), ("5".into(), 0, 2));
    assert_eq!(
        one("\u{2212}5"),
        ("-5".into(), 0, '\u{2212}'.len_utf8() + 1)
    );
    assert_eq!(one("x-5"), ("5".into(), 2, 3));
    assert_eq!(one("a -5"), ("-5".into(), 2, 4));
}

#[test]
fn names_match_by_unicode_lowercasing_not_ascii_only() {
    let rules = CalendarRules::new().with_month("märz", 3);
    for t in ["3 MÄRZ 2026", "3 März 2026", "3 märz 2026"] {
        let d = parse_dates(t, &rules);
        assert_eq!(d.len(), 1, "{t}");
        assert_eq!(d[0].readings[0].value.month, Some(3), "{t}");
    }
    // registering the name upper-case works the same: it is lowercased on the way in
    let rules = CalendarRules::new().with_month("MÄRZ", 3);
    assert_eq!(parse_dates("3 märz 2026", &rules).len(), 1);
}
