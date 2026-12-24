#![allow(missing_docs)]
//! Claims the root README makes about units, pinned against the pack and the code.

use semanticant_pack::Pack;
use semanticant_value::{Decimal, Quantity, UnitTable, ValueError, convert};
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
