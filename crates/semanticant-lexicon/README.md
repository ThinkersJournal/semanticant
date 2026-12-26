# semanticant-lexicon

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant).

* `SenseInventory`: the interface to any sense inventory (lemmas -> senses, typed relations, glosses). `InMemoryInventory` loads one from a data pack
  (`kind = "lexicon"`, files `senses.tsv` and `relations.tsv`, see [RULES.md](RULES.md)). `SenseId` is opaque and local to an inventory; global identity is not this crate's job.
* `Measure<T>`: `score(a, b) -> Verdict<f64>`. Implemented for strings (Levenshtein, Damerau-Levenshtein, Jaro-Winkler, Dice bigrams), token sets (Jaccard, overlap, containment),
  taxonomies (path, Wu-Palmer, Leacock-Chodorow, Resnik, Lin and Jiang-Conrath with intrinsic information content) and vectors from a caller-supplied `Embedder` (cosine). No model ships here.
* Scores are in `[0, 1]` (Resnik scores the information content itself, unscaled, which with the intrinsic IC used here also lies in `[0, 1]`) and carry the reasons for them.

Standard library plus `semanticant-core` and `semanticant-pack`.

## API at a glance

Add `semanticant-lexicon = "0.2"`; everything is at the crate root, no feature flags.

* `InMemoryInventory::from_pack(pack: &Pack) -> Result<InMemoryInventory, InventoryError>` reads a `kind = "lexicon"` pack.
* `SenseInventory` trait: `senses(lemma, &LangTag) -> Vec<SenseId>`, `relations(SenseId, &Relation) -> Vec<SenseId>`, `gloss(SenseId) -> Option<&str>`, `lemmas(SenseId) -> Vec<&str>`, `all_senses() -> Vec<SenseId>`. `SenseId` is a small id with no public constructor (it derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`); `InMemoryInventory::by_key(&str)` and `key(SenseId)` map to and from the pack's own keys.
* `Measure<T: ?Sized>` has one method, `score(&self, a: &T, b: &T) -> Verdict<f64>`. Strings: `Levenshtein`, `DamerauLevenshtein`, `JaroWinkler`, `Dice` (unit structs, `Measure<str>`). Token sets: `Jaccard`, `Overlap`, `Containment` (unit structs, `Measure<BTreeSet<String>>`). Taxonomy: `PathSimilarity`, `WuPalmer`, `Resnik`, `Lin`, `JiangConrath`, `LeacockChodorow`, each a tuple struct wrapping `&dyn SenseInventory` (`WuPalmer(&inv)`), `Measure<SenseId>`. Vectors: `Cosine(embedder)` implements `Measure<str>` for any `Embedder`, whose one method is `embed(&self, text: &str) -> Vec<f32>`.
* Higher is more similar. `Levenshtein::distance(a, b) -> usize` and `DamerauLevenshtein::distance` give the raw edit distance.
* `InventoryError` is the loading error type; `score` returns a `Verdict`, never a `Result`.
* Packs: `senses.tsv` has 4 columns (key, lang, lemmas separated by `|`, gloss); `relations.tsv` has 3 (from key, relation word, to key). The taxonomy measures follow the hypernym relation.
* Scores are similarities in `[0, 1]`, 1 meaning identical (`Levenshtein` is `1 - distance / longer length`; two empty strings score 1). Inputs a measure cannot compare (senses with no common ancestor, a zero vector, a length mismatch) score 0 with a reason; nothing panics or returns an error.
* `SenseInventory` is object-safe. `Levenshtein` and the other string and token measures are `Copy` unit structs; the taxonomy measures hold a reference and so are not `Send` or `Sync` (they hold a `&dyn SenseInventory`).
* Separate dependencies: `semanticant-core` (`LangTag::parse("en")?`, which returns the canonical form, so `en-us` and `en-US` are the same tag, `Verdict` with public `value` and `reasons`, `Reason`) and `semanticant-pack` (`Pack::open(Path::new("dir"))?`), both at `0.2`; this crate re-exports none of them. `use semanticant_lexicon::SenseInventory` is needed to call the trait methods; `from_pack`, `by_key` and `key` are inherent. `by_key(&str) -> Option<SenseId>`, `key(SenseId) -> Option<&str>`. `Relation` is an enum (`Relation::Hypernym`, ...; `Relation::parse(&str)` is case-insensitive and unknown words become `Other(String)`). `Cosine<E>(pub E)` owns its embedder; a negative cosine scores 0.
* `InventoryError` is `WrongKind`, `MissingFile`, `BadRow`, `BadLang`, `DuplicateKey` or `UnknownKey`; it derives `Debug`, `Clone`, `PartialEq` and implements `Display` and `Error`. Packs have no header row (blank lines and `#` lines are skipped, so a header would load as data); `senses` matches the lemma exactly and case-sensitively. `from_pack` adds the inverse links itself (hypernym/hyponym, meronym/holonym) and symmetric synonym/antonym links, so `relations` returns direct targets only and the pack needs no inverse rows. Taxonomy measures allow several parents and are cycle-safe.
* Edge results: token sets are `BTreeSet<String>`; `Jaccard` and `Overlap` score 1 for two empty sets, `Overlap` 0 for one empty set, `Containment` is `|A∩B| / |A|` of the first argument (so an empty first set scores 1). String measures work on Unicode scalar values, case-sensitively, with no normalisation; `Dice` uses character bigrams and compares strings under 2 characters for equality; `JaroWinkler` uses scale 0.1, a prefix cap of 4 and boosts only when the Jaro score is at least 0.7. A `SenseId` from another inventory does not panic: out-of-range ids give `None` or an empty `Vec`, in-range ones silently return the wrong data. Edition 2024, Rust 1.88.

Licence: MIT OR Apache-2.0.

Worked, tested example: ["Comparing strings and looking up senses" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
