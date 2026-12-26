# semanticant-lexicon

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant).

* `SenseInventory`: the interface to any sense inventory (lemmas -> senses, typed relations, glosses). `InMemoryInventory` loads one from a data pack
  (`kind = "lexicon"`, files `senses.tsv` and `relations.tsv`, see `RULES.md`). `SenseId` is opaque and local to an inventory; global identity is not this crate's job.
* `Measure<T>`: `score(a, b) -> Verdict<f64>`. Implemented for strings (Levenshtein, Damerau-Levenshtein, Jaro-Winkler, Dice bigrams), token sets (Jaccard, overlap, containment),
  taxonomies (path, Wu-Palmer, Leacock-Chodorow, Resnik, Lin and Jiang-Conrath with intrinsic information content) and vectors from a caller-supplied `Embedder` (cosine). No model ships here.
* Scores are in `[0, 1]` (Resnik is in raw IC units; see its docs) and carry the reasons for them.

## Your own inventory

`SenseId::from_raw(u32)` issues an id and `raw()` reads it back, so a `SenseInventory` can sit over a database or a service. The number is opaque:
it means something only to the inventory that issued it. Answer an id you never issued with `None` or an empty `Vec`, not a panic.

```rust
use semanticant_core::LangTag;
use semanticant_lexicon::{Measure, PathSimilarity, Relation, SenseId, SenseInventory};

/// Stands in for a database table of (primary key, lemma, gloss, parent key).
struct Db(Vec<(u32, &'static str, &'static str, Option<u32>)>);

impl Db {
    fn row(&self, s: SenseId) -> Option<&(u32, &'static str, &'static str, Option<u32>)> {
        self.0.iter().find(|r| r.0 == s.raw())
    }
}

impl SenseInventory for Db {
    fn senses(&self, lemma: &str, lang: &LangTag) -> Vec<SenseId> {
        let rows = self.0.iter().filter(|r| lang.as_str() == "en" && r.1 == lemma);
        rows.map(|r| SenseId::from_raw(r.0)).collect()
    }
    fn relations(&self, sense: SenseId, rel: &Relation) -> Vec<SenseId> {
        match rel {
            Relation::Hypernym => self.row(sense).and_then(|r| r.3).map(SenseId::from_raw).into_iter().collect(),
            Relation::Hyponym => {
                let rows = self.0.iter().filter(|r| r.3 == Some(sense.raw()));
                rows.map(|r| SenseId::from_raw(r.0)).collect()
            }
            _ => Vec::new(),
        }
    }
    fn gloss(&self, sense: SenseId) -> Option<&str> {
        self.row(sense).map(|r| r.2)
    }
    fn lemmas(&self, sense: SenseId) -> Vec<&str> {
        self.row(sense).map(|r| r.1).into_iter().collect()
    }
    fn all_senses(&self) -> Vec<SenseId> {
        self.0.iter().map(|r| SenseId::from_raw(r.0)).collect()
    }
}

let db = Db(vec![(10, "animal", "a living thing", None), (20, "dog", "a canine", Some(10))]);
let en = LangTag::parse("en").unwrap();
let dog = db.senses("dog", &en)[0];
assert_eq!(dog.raw(), 20);
assert_eq!(PathSimilarity(&db).score(&dog, &dog).value, 1.0);
assert_eq!(db.gloss(SenseId::from_raw(99)), None);
```

Standard library plus `semanticant-core` and `semanticant-pack`. Licence: MIT OR Apache-2.0.

Worked, tested example: ["Comparing strings and looking up senses" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
