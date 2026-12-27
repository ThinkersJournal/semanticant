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

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// root <- mid <- l1, mid <- l2: N = 4, depths 1,2,3,3, descendants 3,2,0,0.
fn chain() -> InMemoryInventory {
    let s = "root\ten\troot\t\nmid\ten\tmid\t\nl1\ten\tl1\t\nl2\ten\tl2\t\n";
    let r = "mid\thypernym\troot\nl1\thypernym\tmid\nl2\thypernym\tmid\n";
    InMemoryInventory::from_pack(&pack("lexicon", s, r)).unwrap()
}

#[test]
fn string_and_token_measure_formulas() {
    // restricted (optimal string alignment) Damerau-Levenshtein: one swap is one edit, `ca` to `abc` is 3
    assert_eq!(DamerauLevenshtein::distance("ab", "ba"), 1);
    assert_eq!(DamerauLevenshtein::distance("ca", "abc"), 3);
    assert_eq!(Levenshtein::distance("ab", "ba"), 2);
    // Dice counts bigrams as a multiset: 2 * common / (|X| + |Y|)
    assert!(close(Dice.score("night", "nacht").value, 0.25));
    assert!(close(Dice.score("aaa", "aa").value, 2.0 / 3.0));
    // Overlap divides by the smaller set, Jaccard by the union
    let a: std::collections::BTreeSet<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
    let b: std::collections::BTreeSet<String> =
        ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    assert!(close(Overlap.score(&a, &b).value, 1.0));
    assert!(close(Jaccard.score(&a, &b).value, 2.0 / 3.0));
    assert!(close(Containment.score(&a, &b).value, 1.0));
    assert!(close(Containment.score(&b, &a).value, 2.0 / 3.0));
}

#[test]
fn taxonomy_measure_formulas() {
    let i = chain();
    let id = |k: &str| i.by_key(k).unwrap();
    let (root, mid, l1, l2) = (id("root"), id("mid"), id("l1"), id("l2"));
    let n = 4f64;
    let ic = |desc: f64| 1.0 - (desc + 1.0).ln() / n.ln();
    // intrinsic IC: 1 - ln(descendants + 1) / ln(N); the root of everything is 0, a leaf 1
    assert!(close(Resnik(&i).score(&root, &root).value, 0.0));
    assert!(close(Resnik(&i).score(&mid, &mid).value, ic(2.0)));
    assert!(close(Resnik(&i).score(&l1, &l1).value, 1.0));
    assert!(close(Resnik(&i).score(&l1, &l2).value, ic(2.0)));
    // path: 1 / (1 + edges through the common ancestor)
    assert!(close(PathSimilarity(&i).score(&l1, &l2).value, 1.0 / 3.0));
    assert!(close(PathSimilarity(&i).score(&l1, &root).value, 1.0 / 3.0));
    // Wu-Palmer: 2 * depth / (edges a + edges b + 2 * depth), a root has depth 1
    assert!(close(WuPalmer(&i).score(&l1, &l2).value, 2.0 / 3.0));
    assert!(close(WuPalmer(&i).score(&l1, &root).value, 2.0 / 4.0));
    // Lin: 2 * IC(lcs) / (IC a + IC b)
    assert!(close(Lin(&i).score(&l1, &l2).value, ic(2.0)));
    // Jiang-Conrath: 1 / (1 + IC a + IC b - 2 * IC lcs)
    assert!(close(
        JiangConrath(&i).score(&l1, &l2).value,
        1.0 / (1.0 + 2.0 - 2.0 * ic(2.0))
    ));
    // Leacock-Chodorow: 1 - ln(nodes on the shortest path) / ln(2 * deepest depth), here 3 and 3
    assert!(close(
        LeacockChodorow(&i).score(&l1, &l2).value,
        1.0 - 3f64.ln() / 6f64.ln()
    ));
    assert!(close(LeacockChodorow(&i).score(&l1, &l1).value, 1.0));
}

#[test]
fn every_measure_is_symmetric_except_containment() {
    let i = chain();
    let id = |k: &str| i.by_key(k).unwrap();
    let pairs = [
        (id("l1"), id("l2")),
        (id("l1"), id("root")),
        (id("mid"), id("l2")),
    ];
    let ms: Vec<Box<dyn Measure<SenseId> + '_>> = vec![
        Box::new(PathSimilarity(&i)),
        Box::new(WuPalmer(&i)),
        Box::new(Resnik(&i)),
        Box::new(Lin(&i)),
        Box::new(JiangConrath(&i)),
        Box::new(LeacockChodorow(&i)),
    ];
    for m in &ms {
        for (a, b) in &pairs {
            assert_eq!(m.score(a, b).value, m.score(b, a).value);
        }
    }
    for (a, b) in [("night", "nacht"), ("ab", "abc"), ("martha", "marhta")] {
        assert_eq!(Levenshtein.score(a, b).value, Levenshtein.score(b, a).value);
        assert_eq!(
            DamerauLevenshtein.score(a, b).value,
            DamerauLevenshtein.score(b, a).value
        );
        assert_eq!(JaroWinkler.score(a, b).value, JaroWinkler.score(b, a).value);
        assert_eq!(Dice.score(a, b).value, Dice.score(b, a).value);
    }
    let s = |v: &[&str]| -> std::collections::BTreeSet<String> {
        v.iter().map(|x| x.to_string()).collect()
    };
    let (x, y) = (s(&["a", "b"]), s(&["b", "c", "d"]));
    assert_eq!(Jaccard.score(&x, &y).value, Jaccard.score(&y, &x).value);
    assert_eq!(Overlap.score(&x, &y).value, Overlap.score(&y, &x).value);
    assert_ne!(
        Containment.score(&x, &y).value,
        Containment.score(&y, &x).value
    );
}

#[test]
fn related_and_other_relations_have_no_inverse_but_synonym_and_antonym_are_symmetric() {
    assert_eq!(Relation::Related.inverse(), None);
    assert_eq!(Relation::Other("x".into()).inverse(), None);
    assert_eq!(Relation::Synonym.inverse(), Some(Relation::Synonym));
    assert_eq!(Relation::Antonym.inverse(), Some(Relation::Antonym));
    assert_eq!(Relation::Meronym.inverse(), Some(Relation::Holonym));
    let s = "a\ten\ta\t\nb\ten\tb\t\n";
    let i = InMemoryInventory::from_pack(&pack("lexicon", s, "a\trelated\tb\na\tsimilar_to\tb\n"))
        .unwrap();
    let (a, b) = (i.by_key("a").unwrap(), i.by_key("b").unwrap());
    assert_eq!(i.relations(a, &Relation::Related), vec![b]);
    assert!(i.relations(b, &Relation::Related).is_empty());
    assert_eq!(
        i.relations(a, &Relation::Other("similar_to".into())),
        vec![b]
    );
    assert!(
        i.relations(b, &Relation::Other("similar_to".into()))
            .is_empty()
    );
}

#[test]
fn a_shared_measure_needs_send_and_sync_spelled_out() {
    fn shared<T: Send + Sync + ?Sized>(_: &T) {}
    let m: Box<dyn Measure<str> + Send + Sync> = Box::new(Dice);
    shared(&*m);
    assert!(close(m.score("ab", "ab").value, 1.0));
}

#[test]
fn depth_is_the_shallowest_path_and_the_deepest_depth_spans_the_whole_inventory() {
    // z has three parents: root (1 edge), l1 and m3 (the latter reaching the second root r2 in 3 edges). Its depth is 2 (shallowest), so the deepest depth stays 3.
    let s = "root\ten\troot\t\nmid\ten\tmid\t\nl1\ten\tl1\t\nl2\ten\tl2\t\nz\ten\tz\t\nr2\ten\tr2\t\nm2\ten\tm2\t\nm3\ten\tm3\t\n";
    let r = "mid\thypernym\troot\nl1\thypernym\tmid\nl2\thypernym\tmid\nz\thypernym\troot\nz\thypernym\tl1\nm2\thypernym\tr2\nm3\thypernym\tm2\nz\thypernym\tm3\n";
    let i = InMemoryInventory::from_pack(&pack("lexicon", s, r)).unwrap();
    let (l1, l2) = (i.by_key("l1").unwrap(), i.by_key("l2").unwrap());
    assert!(close(
        LeacockChodorow(&i).score(&l1, &l2).value,
        1.0 - 3f64.ln() / 6f64.ln()
    ));
    // a deeper sense elsewhere in the inventory changes the scale for every pair: l3 below l1 is at depth 4
    let s2 = format!("{s}l3\ten\tl3\t\n");
    let r2 = format!("{r}l3\thypernym\tl1\n");
    let i2 = InMemoryInventory::from_pack(&pack("lexicon", &s2, &r2)).unwrap();
    let (l1, l2) = (i2.by_key("l1").unwrap(), i2.by_key("l2").unwrap());
    assert!(close(
        LeacockChodorow(&i2).score(&l1, &l2).value,
        1.0 - 3f64.ln() / 8f64.ln()
    ));
}

#[test]
fn a_full_tie_between_common_ancestors_names_the_one_listed_first() {
    let s = "p\ten\tp\t\nq\ten\tq\t\na\ten\ta\t\nb\ten\tb\t\n";
    let r = "a\thypernym\tp\na\thypernym\tq\nb\thypernym\tp\nb\thypernym\tq\n";
    let i = InMemoryInventory::from_pack(&pack("lexicon", s, r)).unwrap();
    let (a, b) = (i.by_key("a").unwrap(), i.by_key("b").unwrap());
    for (x, y) in [(a, b), (b, a)] {
        let v = WuPalmer(&i).score(&x, &y);
        assert!(
            v.reasons[0].note.contains("lcs p "),
            "{}",
            v.reasons[0].note
        );
    }
}

#[test]
fn empty_string_scores_and_a_byte_order_mark_stays_in_the_first_cell() {
    assert!(close(JaroWinkler.score("", "").value, 1.0));
    assert!(close(JaroWinkler.score("", "a").value, 0.0));
    assert!(close(JaroWinkler.score("a", "").value, 0.0));
    assert!(close(DamerauLevenshtein.score("", "").value, 1.0));
    assert!(close(DamerauLevenshtein.score("", "ab").value, 0.0));
    let s = "\u{feff}a\ten\ta\t\nb\ten\tb\t\n";
    let i = InMemoryInventory::from_pack(&pack("lexicon", s, "")).unwrap();
    assert!(i.by_key("a").is_none());
    assert!(i.by_key("\u{feff}a").is_some());
    assert!(i.by_key("b").is_some());
}
