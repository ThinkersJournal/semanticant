#![allow(missing_docs)]
//! Claims the `semanticant-text` README makes about the crate itself (docs/README-CLAIMS-text.md).
use std::path::Path;

fn crate_file(rel: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

/// All `"text.<...>"` string literals in `src/` (the rule ids the crate can emit).
fn emitted_rule_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"text.") {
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
    ids
}

/// README: "Rule ids are in `RULES.md`".
#[test]
fn every_rule_id_the_crate_emits_is_listed_in_rules_md() {
    let rules = crate_file("RULES.md");
    let ids = emitted_rule_ids();
    assert!(
        !ids.is_empty(),
        "found no rule ids in src/ (the scan itself is broken)"
    );
    for id in &ids {
        assert!(
            rules.contains(&format!("`{id}`")),
            "{id} is emitted but not in RULES.md"
        );
    }
}

/// README: "Tokenisation and sentence boundaries follow UAX #29 via `unicode-segmentation`".
#[test]
fn unicode_segmentation_is_a_dependency() {
    let toml = crate_file("Cargo.toml");
    let deps = toml
        .split("[dependencies]")
        .nth(1)
        .expect("a [dependencies] table");
    assert!(
        deps.lines()
            .any(|l| l.trim_start().starts_with("unicode-segmentation"))
    );
}

/// README links "Splitting sentences and folding case" in the root README.
#[test]
fn the_linked_root_readme_section_exists() {
    let root =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))
            .unwrap();
    assert!(
        root.lines()
            .any(|l| l.trim() == "### Splitting sentences and folding case")
    );
}
