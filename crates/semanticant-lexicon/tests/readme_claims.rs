#![allow(missing_docs)]
//! Claims the `semanticant-lexicon` README makes (docs/README-CLAIMS-lexicon.md).
use semanticant_lexicon::*;
use std::collections::BTreeSet;
use std::path::Path;

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// README: "Scores are in [0, 1] and carry the reasons for them" (string and token-set measures; the
/// taxonomy measures are pinned in `lexicon.rs`, Resnik is the documented exception).
#[test]
fn string_and_token_scores_are_in_unit_range_and_carry_reasons() {
    let strings = [
        ("kitten", "sitting"),
        ("", ""),
        ("a", "b"),
        ("abc", "abc"),
        ("abc", ""),
        ("héllo", "hello"),
        ("ab", "ba"),
    ];
    let measures: [(&str, &dyn Measure<str>); 4] = [
        ("levenshtein", &Levenshtein),
        ("damerau", &DamerauLevenshtein),
        ("jaro_winkler", &JaroWinkler),
        ("dice", &Dice),
    ];
    for (name, m) in measures {
        for (a, b) in strings {
            let v = m.score(a, b);
            assert!(
                (0.0..=1.0).contains(&v.value),
                "{name}({a:?},{b:?}) = {}",
                v.value
            );
            assert!(!v.reasons.is_empty(), "{name}({a:?},{b:?}) has no reason");
        }
    }
    let sets = [
        (set(&["a", "b", "c"]), set(&["b", "c", "d", "e"])),
        (set(&[]), set(&[])),
        (set(&[]), set(&["x"])),
        (set(&["x"]), set(&[])),
        (set(&["x"]), set(&["x"])),
    ];
    let tokens: [(&str, &dyn Measure<BTreeSet<String>>); 3] = [
        ("jaccard", &Jaccard),
        ("overlap", &Overlap),
        ("containment", &Containment),
    ];
    for (name, m) in tokens {
        for (a, b) in &sets {
            let v = m.score(a, b);
            assert!(
                (0.0..=1.0).contains(&v.value),
                "{name}({a:?},{b:?}) = {}",
                v.value
            );
            assert!(!v.reasons.is_empty(), "{name}({a:?},{b:?}) has no reason");
        }
    }
}

/// README: "Standard library plus `semanticant-core` and `semanticant-pack`".
#[test]
fn the_crate_depends_on_exactly_core_and_pack() {
    let toml =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let mut in_deps = false;
    let mut deps = Vec::new();
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            in_deps = line == "[dependencies]";
        } else if in_deps && !line.is_empty() && !line.starts_with('#') {
            deps.push(line.split('=').next().unwrap().trim().to_string());
        }
    }
    assert_eq!(
        deps,
        vec![
            "semanticant-core".to_string(),
            "semanticant-pack".to_string()
        ]
    );
}

/// README: "see `RULES.md`": every `lexicon.*` reason id in `src/` is listed there.
#[test]
fn every_rule_id_the_crate_emits_is_listed_in_rules_md() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(dir.join("RULES.md")).unwrap();
    let mut ids = Vec::new();
    for e in std::fs::read_dir(dir.join("src")).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"lexicon.") {
            let tail = &rest[i + 1..];
            let end = tail.find('"').unwrap();
            let id = &tail[..end];
            if id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '.' || c == '_')
            {
                ids.push(id.to_string());
            }
            rest = &tail[end + 1..];
        }
    }
    ids.sort();
    ids.dedup();
    assert!(ids.len() >= 15, "the scan found {ids:?}; it is broken");
    for id in &ids {
        assert!(
            rules.contains(&format!("`{id}`")),
            "{id} is emitted but not in RULES.md"
        );
    }
}

/// README links "Comparing strings and looking up senses" in the root README.
#[test]
fn the_linked_root_readme_section_exists() {
    let root =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))
            .unwrap();
    assert!(
        root.lines()
            .any(|l| l.trim() == "### Comparing strings and looking up senses")
    );
}
