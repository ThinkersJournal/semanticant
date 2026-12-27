#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance};
use semanticant_lexicon::*;
use semanticant_pack::{Pack, sha256_hex};
use std::collections::HashMap;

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

// entity(root) <- animal, plant ; animal <- dog, cat ; plant <- tree ; rock (separate root). N = 7.
const SENSES: &str = "# key lang lemmas gloss
entity\ten\tentity|thing\ta thing
animal\ten\tanimal\ta living creature
plant\ten\tplant|flora\t
dog\ten\tdog|hound\ta canine
cat\ten\tcat\ta feline
tree\ten\ttree\ta woody plant
rock\ten\trock\t
";
const RELS: &str = "animal\thypernym\tentity
plant\thypernym\tentity
dog\thypernym\tanimal
cat\thypernym\tanimal
tree\thypernym\tplant
dog\tantonym\tcat
dog\tsynonym\thound_sense_is_not_here_but_fine_below
";

fn inv() -> InMemoryInventory {
    let rels = RELS.replace(
        "dog\tsynonym\thound_sense_is_not_here_but_fine_below\n",
        "dog\tfriend-of\ttree\n",
    );
    InMemoryInventory::from_pack(&pack("lexicon", SENSES, &rels)).unwrap()
}

fn id(i: &InMemoryInventory, k: &str) -> SenseId {
    i.by_key(k).unwrap()
}

#[test]
fn a_sense_scored_against_itself_is_one_except_under_resnik() {
    let i = inv();
    for k in ["entity", "animal", "dog", "rock"] {
        let s = id(&i, k);
        let all_but_resnik: [&dyn Measure<SenseId>; 5] = [
            &PathSimilarity(&i),
            &WuPalmer(&i),
            &Lin(&i),
            &JiangConrath(&i),
            &LeacockChodorow(&i),
        ];
        for m in all_but_resnik {
            assert_eq!(m.score(&s, &s).value, 1.0, "{k}");
        }
    }
    // Resnik scores the information content itself: 1 for a leaf, below 1 for a sense with children
    assert_eq!(Resnik(&i).score(&id(&i, "dog"), &id(&i, "dog")).value, 1.0);
    let root = Resnik(&i).score(&id(&i, "entity"), &id(&i, "entity")).value;
    assert!((0.0..1.0).contains(&root), "{root}");
}

#[test]
fn measure_is_object_safe() {
    let ms: Vec<Box<dyn Measure<str>>> = vec![Box::new(Levenshtein), Box::new(Dice)];
    assert_eq!(ms[0].score("a", "a").value, 1.0);
    let i = inv();
    let m: Box<dyn Measure<SenseId> + '_> = Box::new(WuPalmer(&i));
    let d = id(&i, "dog");
    assert_eq!(m.score(&d, &d).value, 1.0);
}

#[test]
fn error_strings_are_the_found_kind_and_the_raw_lang_cell() {
    assert_eq!(
        InMemoryInventory::from_pack(&pack("abbreviations", SENSES, RELS)).unwrap_err(),
        InventoryError::WrongKind("abbreviations".into())
    );
    assert_eq!(
        InMemoryInventory::from_pack(&pack("lexicon", "a\ten_x\tx\tg\n", "")).unwrap_err(),
        InventoryError::BadLang("en_x".into())
    );
}

#[test]
fn sha256_hex_takes_bytes_and_returns_a_string() {
    let h: String = sha256_hex(b"abc");
    assert_eq!(h.len(), 64);
}

#[test]
fn crlf_rows_load_like_lf_rows() {
    let senses = "a\ten\tx|y\tg\r\nb\ten\tz\t\r\n";
    let rels = "a\thypernym\tb\r\n";
    let lf = InMemoryInventory::from_pack(&pack(
        "lexicon",
        &senses.replace("\r\n", "\n"),
        &rels.replace("\r\n", "\n"),
    ))
    .unwrap();
    let crlf = InMemoryInventory::from_pack(&pack("lexicon", senses, rels)).unwrap();
    let (a, b) = (id(&crlf, "a"), id(&crlf, "b"));
    assert_eq!(crlf.gloss(a), Some("g"));
    assert_eq!(crlf.gloss(b), None);
    assert_eq!(crlf.lemmas(a), vec!["x", "y"]);
    assert_eq!(crlf.relations(a, &Relation::Hypernym), vec![b]);
    assert_eq!(crlf.gloss(id(&lf, "a")), crlf.gloss(a));
}

#[test]
fn a_verdict_of_f64_compares_with_partial_eq() {
    let i = inv();
    let (d, c) = (id(&i, "dog"), id(&i, "cat"));
    let m = WuPalmer(&i);
    assert_eq!(m.score(&d, &c), m.score(&d, &c));
    assert_ne!(m.score(&d, &c), m.score(&d, &d));
}
