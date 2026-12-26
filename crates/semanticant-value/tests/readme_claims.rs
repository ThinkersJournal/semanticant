#![allow(missing_docs)]
//! Claims the root README makes about units, pinned against the pack and the code.

use semanticant_pack::Pack;
use semanticant_value::{
    CalendarRules, Decimal, NumberRules, Quantity, UnitTable, ValueError, convert, parse_dates,
    parse_numbers, parse_quantities, parse_times,
};
use std::collections::BTreeMap;
use std::path::Path;

fn root(p: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(p)
}

fn units() -> UnitTable {
    UnitTable::from_pack(&Pack::open(&root("packs/en/units")).unwrap()).unwrap()
}

/// (dimension, factor, offset) per unit id, read straight from `units.tsv`.
fn pack_rows() -> BTreeMap<String, (String, String, String)> {
    let text = std::fs::read_to_string(root("packs/en/units/units.tsv")).unwrap();
    let mut rows = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        rows.entry(f[1].to_string()).or_insert((
            f[2].to_string(),
            f[3].to_string(),
            f.get(4).unwrap_or(&"0").to_string(),
        ));
    }
    rows
}

/// The README's unit table: rows `| `id` | dimension | factor | offset |` between the two marker comments.
fn readme_rows() -> BTreeMap<String, (String, String, String)> {
    let text = std::fs::read_to_string(root("README.md")).unwrap();
    let start = text
        .find("<!-- units-table:start -->")
        .expect("start marker in README");
    let end = text
        .find("<!-- units-table:end -->")
        .expect("end marker in README");
    let mut rows = BTreeMap::new();
    for line in text[start..end].lines().filter(|l| l.starts_with("| `")) {
        let c: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        rows.insert(
            c[0].trim_matches('`').to_string(),
            (c[1].to_string(), c[2].to_string(), c[3].to_string()),
        );
    }
    rows
}

#[test]
fn the_readme_unit_table_matches_the_pack_exactly() {
    assert_eq!(readme_rows(), pack_rows());
}

#[test]
fn convert_rounds_a_non_terminating_quotient_at_28_decimal_places() {
    let q = Quantity {
        value: Decimal::from(1),
        unit: "m".to_string(),
    };
    let ft = convert(&q, "ft", &units()).unwrap().value;
    assert_eq!(ft.to_string(), "3.2808398950131233595800524934");
}

#[test]
fn convert_is_exact_when_the_result_terminates() {
    let q = Quantity {
        value: Decimal::from(30),
        unit: "cm".to_string(),
    };
    assert_eq!(convert(&q, "m", &units()).unwrap().value.to_string(), "0.3");
}

#[test]
fn unit_get_and_convert_errors_work_with_question_mark_into_a_boxed_error() {
    fn run() -> Result<String, Box<dyn std::error::Error>> {
        let u = UnitTable::from_pack(&Pack::open(&root("packs/en/units"))?)?;
        let q = Quantity {
            value: Decimal::from(5),
            unit: "kg".to_string(),
        };
        Ok(convert(&q, "g", &u)?.value.to_string())
    }
    assert_eq!(run().unwrap(), "5000");
    fn bad() -> Result<(), Box<dyn std::error::Error>> {
        let u = units();
        let q = Quantity {
            value: Decimal::from(5),
            unit: "kg".to_string(),
        };
        convert(&q, "m", &u)?;
        Ok(())
    }
    assert_eq!(
        bad().unwrap_err().to_string(),
        "cannot convert mass to length"
    );
    fn _value_error_is_an_error(e: ValueError) -> Box<dyn std::error::Error> {
        Box::new(e)
    }
}

// ---- claims of crates/semanticant-value/README.md (docs/README-CLAIMS-value.md) ----

fn en(name: &str) -> Pack {
    Pack::open(&root(&format!("packs/en/{name}"))).unwrap()
}
fn nr() -> NumberRules {
    NumberRules::from_pack(&en("number-words"), '.', &[',']).unwrap()
}
fn cal() -> CalendarRules {
    CalendarRules::from_pack(&en("calendar")).unwrap()
}

/// README: "Values are `rust_decimal::Decimal`" (and `Decimal` is re-exported).
#[test]
fn number_values_are_decimals() {
    let n = parse_numbers("pay 12.50 now", &nr());
    assert_eq!(n.len(), 1);
    let v: Decimal = n[0].value.value;
    assert_eq!(v.to_string(), "12.50");
}

/// README "Not covered yet: ... fractions and ranges ("1/2", "3-5")": a range is two numbers, not one value.
#[test]
fn a_range_is_two_numbers_and_a_fraction_is_not_one_value() {
    let r: Vec<String> = parse_numbers("pages 3-5", &nr())
        .iter()
        .map(|v| v.value.value.to_string())
        .collect();
    assert_eq!(r, vec!["3", "5"]);
    let f: Vec<String> = parse_numbers("add 1/2 cup", &nr())
        .iter()
        .map(|v| v.value.value.to_string())
        .collect();
    assert!(
        !f.contains(&"0.5".to_string()),
        "1/2 must not become 0.5: {f:?}"
    );
}

/// README "Not covered yet: ... multipliers like "3 million"": the digit number stays 3.
#[test]
fn a_digit_number_followed_by_a_scale_word_is_not_multiplied() {
    let r: Vec<String> = parse_numbers("3 million people", &nr())
        .iter()
        .map(|v| v.value.value.to_string())
        .collect();
    assert!(r.contains(&"3".to_string()), "{r:?}");
    assert!(!r.contains(&"3000000".to_string()), "{r:?}");
}

/// README "Not covered yet: time zones and offsets": a zone after a time is not part of it.
#[test]
fn a_time_zone_is_not_part_of_the_time() {
    let t = "at 10:30 UTC";
    let r = parse_times(t, &cal());
    assert_eq!(r.len(), 1);
    assert_eq!(&t[r[0].value.span.start()..r[0].value.span.end()], "10:30");
}

/// README "Not covered yet: two-digit years".
#[test]
fn a_two_digit_year_is_not_read_as_a_year() {
    for m in parse_dates("on 3/5/26 only", &cal()) {
        for r in &m.readings {
            assert_ne!(r.value.year, Some(26), "26 must not be read as a year");
            assert_ne!(r.value.year, Some(2026), "26 must not be widened to 2026");
        }
    }
}

/// README "compound units ("km/h" is just a surface form if the pack lists it)": the English pack lists no
/// "km/h", so no quantity covers the whole of "5 km/h".
#[test]
fn a_compound_unit_is_not_read_unless_the_pack_lists_it() {
    let t = "5 km/h";
    let q = parse_quantities(t, &nr(), &UnitTable::from_pack(&en("units")).unwrap());
    let spans: Vec<&str> = q
        .iter()
        .map(|x| &t[x.value.span.start()..x.value.span.end()])
        .collect();
    eprintln!("quantities in {t:?}: {spans:?}");
    assert!(!spans.contains(&"5 km/h"), "{spans:?}");
}

/// README: "Every result carries `Reason`s (ids in `RULES.md`)": every `value.*` id in `src/` is listed.
#[test]
fn every_rule_id_the_crate_emits_is_listed_in_rules_md() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(dir.join("RULES.md")).unwrap();
    let mut ids = Vec::new();
    for e in std::fs::read_dir(dir.join("src")).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"value.") {
            let tail = &rest[i + 1..];
            let end = tail.find('"').unwrap();
            let id = &tail[..end];
            if id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
            {
                ids.push(id.to_string());
            }
            rest = &tail[end + 1..];
        }
    }
    ids.sort();
    ids.dedup();
    assert!(ids.len() >= 10, "the scan found {ids:?}; it is broken");
    for id in &ids {
        assert!(
            rules.contains(&format!("`{id}`")),
            "{id} is emitted but not in RULES.md"
        );
    }
}
