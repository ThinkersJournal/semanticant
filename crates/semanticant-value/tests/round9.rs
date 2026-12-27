#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance};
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

fn pack(kind: &str, file: &str, body: &str) -> Pack {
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
        files: vec![FileEntry {
            name: file.into(),
            sha256: Sha256Hex::parse(&sha256_hex(body.as_bytes())).unwrap(),
        }],
    };
    let data: HashMap<String, Vec<u8>> = [(file.to_string(), body.as_bytes().to_vec())].into();
    Pack::from_parts(m, data).unwrap()
}

#[test]
fn numeric_pack_cells_are_plain_decimal_text() {
    let units = |factor: &str, offset: Option<&str>| {
        let row = match offset {
            Some(o) => format!("m\tm\tlength\t{factor}\t{o}\n"),
            None => format!("m\tm\tlength\t{factor}\n"),
        };
        UnitTable::from_pack(&pack("units", "units.tsv", &row))
    };
    // a decimal point, an optional sign, surrounding spaces are trimmed
    assert!(units("1000", None).is_ok());
    assert!(units(" 0.001 ", None).is_ok());
    assert!(units("1", Some(" 273.15 ")).is_ok());
    assert!(units("1", Some("-17.5")).is_ok());
    // an exponent is read (`Decimal::from_str`); no thousands separator, no decimal comma
    let t = units("1e3", None).unwrap();
    assert_eq!(t.get("m").unwrap().factor, Decimal::from(1000));
    for bad in ["1,000", "1,5", "one", ""] {
        assert!(
            matches!(
                units(bad, None),
                Err(ValueError::BadRow(
                    "units.tsv",
                    1,
                    "factor is not a decimal"
                ))
            ),
            "{bad:?}"
        );
    }
    assert!(matches!(
        units("1", Some("1,5")),
        Err(ValueError::BadRow(
            "units.tsv",
            1,
            "offset is not a decimal"
        ))
    ));
    // a number-word value is a whole number (digits only, trimmed)
    let words = |v: &str| {
        NumberRules::from_pack(
            &pack("number-words", "words.tsv", &format!("five\tunit\t{v}\n")),
            '.',
            &[','],
        )
    };
    assert!(words("5").is_ok());
    assert!(words(" 5 ").is_ok());
    for bad in ["5.0", "5e0", "five", "-5", ""] {
        assert!(
            matches!(words(bad), Err(ValueError::BadRow("words.tsv", 1, _))),
            "{bad:?}"
        );
    }
}

#[test]
fn parsed_numbers_keep_the_scale_of_their_digits() {
    let nr = NumberRules::from_pack(&open("number-words"), '.', &[',']).unwrap();
    let one = |t: &str| {
        let n = parse_numbers(t, &nr);
        assert_eq!(n.len(), 1, "{t}");
        n[0].value.value
    };
    assert_eq!(one("1.50").to_string(), "1.50");
    assert_eq!(one("1.5").to_string(), "1.5");
    assert_eq!(one("007").to_string(), "7");
    assert_eq!(one("1,000").to_string(), "1000");
    // equal as values whatever the scale
    assert_eq!(one("1.50"), one("1.5"));
}

#[test]
fn an_omitted_offset_is_zero_and_a_conversion_result_is_normalised() {
    use std::str::FromStr;
    let table = |u_row: &str| {
        UnitTable::from_pack(&pack(
            "units",
            "units.tsv",
            &format!("b\tb\td\t1\nu\tu\td\t{u_row}\n"),
        ))
        .unwrap()
    };
    let q = |v: &str, unit: &str| Quantity {
        value: Decimal::from_str(v).unwrap(),
        unit: unit.into(),
    };
    let (without, with_zero) = (table("2"), table("2\t0"));
    let a = convert(&q("5", "u"), "b", &without).unwrap().value;
    let b = convert(&q("5", "u"), "b", &with_zero).unwrap().value;
    assert_eq!(a, Decimal::from(10));
    assert_eq!(a, b);
    // the result is normalised: `1.50 b` to `b` is 1.5, with no trailing zero
    let r = convert(&q("1.50", "b"), "b", &without).unwrap().value;
    assert_eq!(r.to_string(), "1.5");
}
