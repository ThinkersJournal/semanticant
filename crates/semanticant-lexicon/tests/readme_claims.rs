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

/// A lexicon pack with one unrelated sense per key.
fn inventory(keys: &[&str]) -> InMemoryInventory {
    use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
    let senses: String = keys
        .iter()
        .map(|k| format!("{k}\ten\t{k}\tgloss of {k}\n"))
        .collect();
    let files = [("senses.tsv", senses), ("relations.tsv", String::new())];
    let manifest = Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: "lexicon".into(),
        schema: SCHEMA_VERSION,
        lang: None,
        provenance: semanticant_core::Provenance {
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
                sha256: Sha256Hex::parse(&semanticant_pack::sha256_hex(b.as_bytes())).unwrap(),
            })
            .collect(),
    };
    let data = files
        .iter()
        .map(|(n, b)| ((*n).to_string(), b.clone().into_bytes()))
        .collect();
    let pack = semanticant_pack::Pack::from_parts(manifest, data).unwrap();
    InMemoryInventory::from_pack(&pack).unwrap()
}

/// README: "A `SenseId` from another inventory does not panic: out-of-range ids give `None` or an
/// empty `Vec`, in-range ones silently return another sense's data. Taxonomy measures treat an
/// out-of-range id as an isolated sense (0 against other ids)."
#[test]
fn a_sense_id_from_another_inventory_does_not_panic() {
    let small = inventory(&["only"]);
    let big = inventory(&["a", "b", "c"]);
    let in_range = big.by_key("a").unwrap();
    assert_eq!(small.gloss(in_range), Some("gloss of only"));
    assert_eq!(small.lemmas(in_range), vec!["only"]);

    let out = big.by_key("c").unwrap();
    assert_eq!(small.gloss(out), None);
    assert_eq!(small.key(out), None);
    assert!(small.lemmas(out).is_empty());
    assert!(small.relations(out, &Relation::Hypernym).is_empty());
    let only = small.by_key("only").unwrap();
    let measures: [(&str, &dyn Measure<SenseId>); 6] = [
        ("path", &PathSimilarity(&small)),
        ("wu_palmer", &WuPalmer(&small)),
        ("resnik", &Resnik(&small)),
        ("lin", &Lin(&small)),
        ("jiang_conrath", &JiangConrath(&small)),
        ("leacock_chodorow", &LeacockChodorow(&small)),
    ];
    for (name, m) in measures {
        assert_eq!(m.score(&out, &only).value, 0.0, "{name}");
    }
}
