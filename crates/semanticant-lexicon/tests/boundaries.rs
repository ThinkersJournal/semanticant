#![allow(missing_docs)]
//! Boundary tests that pin behaviour found unpinned by the whole-crate mutation run (docs/MUTATION-semanticant-lexicon.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance};
use semanticant_lexicon::*;
use semanticant_pack::{Pack, sha256_hex};
use std::collections::HashMap;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-4, "{a} != {b}");
}

#[test]
fn every_relation_has_the_right_inverse() {
    assert_eq!(Relation::Hypernym.inverse(), Some(Relation::Hyponym));
    assert_eq!(Relation::Hyponym.inverse(), Some(Relation::Hypernym));
    assert_eq!(Relation::Meronym.inverse(), Some(Relation::Holonym));
    assert_eq!(Relation::Holonym.inverse(), Some(Relation::Meronym));
    assert_eq!(Relation::Synonym.inverse(), Some(Relation::Synonym));
    assert_eq!(Relation::Antonym.inverse(), Some(Relation::Antonym));
    assert_eq!(Relation::Related.inverse(), None);
    assert_eq!(Relation::Other("x".into()).inverse(), None);
}

#[test]
fn inventory_errors_say_what_is_wrong() {
    let m = |e: InventoryError| e.to_string();
    assert!(m(InventoryError::WrongKind("units".into())).contains("units"));
    assert!(m(InventoryError::MissingFile("senses.tsv")).contains("senses.tsv"));
    let bad = m(InventoryError::BadRow("relations.tsv", 3));
    assert!(bad.contains("relations.tsv") && bad.contains('3'), "{bad}");
    assert!(m(InventoryError::BadLang("e n".into())).contains("e n"));
    assert!(m(InventoryError::DuplicateKey("dog".into())).contains("dog"));
    assert!(m(InventoryError::UnknownKey("cat".into())).contains("cat"));
}

#[test]
fn levenshtein_counts_deletions_down_to_a_short_string() {
    assert_eq!(Levenshtein::distance("abc", "x"), 3);
    assert_eq!(Levenshtein::distance("abcd", "x"), 4);
    assert_eq!(Levenshtein::distance("x", "abc"), 3);
    // an equal letter after a non-zero row costs nothing; a product in place of the sum would score 0
    assert_eq!(Levenshtein::distance("ab", "cb"), 1);
    assert_eq!(Levenshtein::distance("kitten", "sitting"), 3);
    // a deletion in the middle needs the cell above, not the diagonal one
    assert_eq!(Levenshtein::distance("abc", "ac"), 1);
    assert_eq!(Levenshtein::distance("sitting", "kitten"), 3);
}

#[test]
fn jaro_finds_a_match_exactly_one_window_ahead() {
    // "bcda" vs "abcd": window 1; the first 'b' matches one place ahead, three matches, no transposition.
    close(JaroWinkler.score("bcda", "abcd").value, 5.0 / 6.0);
}

#[test]
fn jaro_counts_transpositions_against_the_right_letters() {
    // the classic pair: Jaro 0.9444, Jaro-Winkler 0.9611
    close(JaroWinkler.score("martha", "marhta").value, 0.961_111);
    close(JaroWinkler.score("dixon", "dicksonx").value, 0.813_333);
}

#[test]
fn dice_names_the_short_string_rule_when_either_side_is_short() {
    for (a, b) in [("a", "bcd"), ("bcd", "a")] {
        let v = Dice.score(a, b);
        close(v.value, 0.0);
        assert!(
            v.reasons.iter().any(|r| r.note.contains("under 2 chars")),
            "{a:?} {b:?}: {:?}",
            v.reasons
        );
    }
}

fn en() -> LangTag {
    LangTag::parse("en").unwrap()
}

fn pack(kind: &str, senses: &str, rels: &str) -> Pack {
    let files = [("senses.tsv", senses), ("relations.tsv", rels)];
    let m = Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: kind.into(),
        schema: SCHEMA_VERSION,
        lang: Some(en()),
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

// Two common ancestors at the same depth: y (listed first, so the lower id) is reached in 1 + 4 edges,
// x in 2 + 2. The shorter total wins; a product or a reversed comparison would pick y.
#[test]
fn the_common_ancestor_with_the_shorter_total_distance_wins_a_depth_tie() {
    let senses = "r\ten\tr\t
y\ten\ty\t
x\ten\tx\t
m1\ten\tm1\t
m2\ten\tm2\t
n1\ten\tn1\t
n2\ten\tn2\t
n3\ten\tn3\t
a\ten\ta\t
b\ten\tb\t
";
    let rels = "y\thypernym\tr
x\thypernym\tr
m1\thypernym\tx
m2\thypernym\tx
a\thypernym\tm1
b\thypernym\tm2
a\thypernym\ty
n1\thypernym\tn2
n2\thypernym\tn3
n3\thypernym\ty
b\thypernym\tn1
";
    let inv = InMemoryInventory::from_pack(&pack("lexicon", senses, rels)).unwrap();
    let (a, b) = (inv.by_key("a").unwrap(), inv.by_key("b").unwrap());
    let v = WuPalmer(&inv).score(&a, &b);
    assert!(
        v.reasons
            .iter()
            .any(|r| r.note.contains("lcs x at depth 2")),
        "{:?}",
        v.reasons
    );
}

// Two common ancestors with the same score and the same summed distance: the lower id (listed first) is named.
#[test]
fn a_full_tie_between_common_ancestors_names_the_lower_id() {
    let senses = "p\ten\tp\t\nq\ten\tq\t\na\ten\ta\t\nb\ten\tb\t\n";
    let rels = "a\thypernym\tp\na\thypernym\tq\nb\thypernym\tp\nb\thypernym\tq\n";
    let inv = InMemoryInventory::from_pack(&pack("lexicon", senses, rels)).unwrap();
    let (a, b) = (inv.by_key("a").unwrap(), inv.by_key("b").unwrap());
    let v = WuPalmer(&inv).score(&a, &b);
    assert!(v.reasons[0].note.contains("lcs p "), "{}", v.reasons[0].note);
    let v = WuPalmer(&inv).score(&b, &a);
    assert!(v.reasons[0].note.contains("lcs p "), "{}", v.reasons[0].note);
}
