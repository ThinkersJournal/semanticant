# semanticant-lexicon

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant).

* `SenseInventory`: the interface to any sense inventory (lemmas -> senses, typed relations, glosses). `InMemoryInventory` loads one from a data pack
  (`kind = "lexicon"`, files `senses.tsv` and `relations.tsv`, see `RULES.md`). `SenseId` is opaque and local to an inventory; global identity is not this crate's job.
* `Measure<T>`: `score(a, b) -> Verdict<f64>`. Implemented for strings (Levenshtein, Damerau-Levenshtein, Jaro-Winkler, Dice bigrams), token sets (Jaccard, overlap, containment),
  taxonomies (path, Wu-Palmer, Leacock-Chodorow, Resnik, Lin and Jiang-Conrath with intrinsic information content) and vectors from a caller-supplied `Embedder` (cosine). No model ships here.
* Scores are in `[0, 1]` (Resnik is in raw IC units; see its docs) and carry the reasons for them.

Standard library plus `semanticant-core` and `semanticant-pack`.

## API at a glance

Add `semanticant-lexicon = "0.2"`; everything is at the crate root, no feature flags.

* `InMemoryInventory::from_pack(pack: &Pack) -> Result<InMemoryInventory, InventoryError>` reads a `kind = "lexicon"` pack.
* `SenseInventory` trait: `senses(lemma, &LangTag) -> Vec<SenseId>`, `relations(SenseId, &Relation) -> Vec<SenseId>`, `gloss(SenseId) -> Option<&str>`, `lemmas(SenseId) -> Vec<&str>`, `all_senses() -> Vec<SenseId>`. `SenseId` is a small id with no public constructor; `InMemoryInventory::by_key(&str)` and `key(SenseId)` map to and from the pack's own keys.
* `Measure<T: ?Sized>` has one method, `score(&self, a: &T, b: &T) -> Verdict<f64>`. Strings: `Levenshtein`, `DamerauLevenshtein`, `JaroWinkler`, `Dice` (unit structs, `Measure<str>`). Token sets: `Jaccard`, `Overlap`, `Containment` (unit structs, `Measure<BTreeSet<String>>`). Taxonomy: `PathSimilarity`, `WuPalmer`, `Resnik`, `Lin`, `JiangConrath`, `LeacockChodorow`, each a tuple struct wrapping `&dyn SenseInventory` (`WuPalmer(&inv)`), `Measure<SenseId>`. Vectors: `Cosine(embedder)` implements `Measure<str>` for any `Embedder`, whose one method is `embed(&self, text: &str) -> Vec<f32>`.
* Higher is more similar. `Levenshtein::distance(a, b) -> usize` and `DamerauLevenshtein::distance` give the raw edit distance.
* `InventoryError` is the loading error type; `score` returns a `Verdict`, never a `Result`.

Licence: MIT OR Apache-2.0.

Worked, tested example: ["Comparing strings and looking up senses" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
