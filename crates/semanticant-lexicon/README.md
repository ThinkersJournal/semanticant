# semanticant-lexicon

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant).

* `SenseInventory`: the interface to any sense inventory (lemmas -> senses, typed relations, glosses). `InMemoryInventory` loads one from a data pack
  (`kind = "lexicon"`, files `senses.tsv` and `relations.tsv`, see [RULES.md](RULES.md)). `SenseId` is opaque and local to an inventory; global identity is not this crate's job.
* `Measure<T>`: `score(a, b) -> Verdict<f64>`. Implemented for strings (Levenshtein, Damerau-Levenshtein, Jaro-Winkler, Dice bigrams), token sets (Jaccard, overlap, containment),
  taxonomies (path, Wu-Palmer, Leacock-Chodorow, Resnik, Lin and Jiang-Conrath with intrinsic information content) and vectors from a caller-supplied `Embedder` (cosine). No model ships here.
* A sense scored against itself is 1 under every taxonomy measure except `Resnik`, which gives its information content (1 for a leaf, below 1 for a sense with children). `Measure` is object-safe (`Box<dyn Measure<str>>`). Scores are in `[0, 1]` (Resnik scores the information content itself, unscaled, which with the intrinsic IC used here also lies in `[0, 1]`) and carry the reasons for them.

Standard library plus `semanticant-core` and `semanticant-pack`.

## API at a glance

Add `semanticant-lexicon = "0.2"`; everything is at the crate root, no feature flags.

* `InMemoryInventory::from_pack(pack: &Pack) -> Result<InMemoryInventory, InventoryError>` reads a `kind = "lexicon"` pack.
* `SenseInventory` trait: `senses(lemma: &str, &LangTag) -> Vec<SenseId>`, `relations(SenseId, &Relation) -> Vec<SenseId>`, `gloss(SenseId) -> Option<&str>`, `lemmas(SenseId) -> Vec<&str>`, `all_senses() -> Vec<SenseId>` (all take `&self`; none has a default). `SenseId` is a small id (`SenseId::from_raw(u32)` makes one and `raw()` reads it back; it derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`); `InMemoryInventory::by_key(&str)` and `key(SenseId)` map to and from the pack's own keys.
* `Measure<T: ?Sized>` has one method, `score(&self, a: &T, b: &T) -> Verdict<f64>`; calling it needs `use semanticant_lexicon::Measure`. Strings: `Levenshtein`, `DamerauLevenshtein`, `JaroWinkler`, `Dice` (unit structs, `Measure<str>`). Token sets: `Jaccard`, `Overlap`, `Containment` (unit structs, `Measure<BTreeSet<String>>`). Taxonomy: `PathSimilarity`, `WuPalmer`, `Resnik`, `Lin`, `JiangConrath`, `LeacockChodorow`, each a tuple struct wrapping `&dyn SenseInventory` (`WuPalmer(&inv)`), `Measure<SenseId>`; declared `X<'a>(pub &'a dyn SenseInventory)`, not `Clone` or `Copy`. Vectors: `Cosine(embedder)` implements `Measure<str>` for any `Embedder`, whose one method is `embed(&self, text: &str) -> Vec<f32>` (no `Send`/`Sync` bound; `&E` is not itself an `Embedder`).
* What each measure computes (formulas are in the rustdoc of each type; a named test pins each line): `Levenshtein` and `DamerauLevenshtein` are `1 - distance / longer length`, the latter the restricted (optimal string alignment) form where `ca` to `abc` is 3 edits; `JaroWinkler` and `DamerauLevenshtein` score two empty strings 1 and an empty string against a non-empty one 0; `Dice` is `2 * common / (|X| + |Y|)` over the bigrams as a multiset; `Jaccard` is `|A∩B| / |A∪B|`, `Overlap` divides by the smaller set. Taxonomy: `PathSimilarity` is `1 / (1 + edges)` through the best common ancestor; `WuPalmer` is `2 * depth / (edges a + edges b + 2 * depth)` with a root at depth 1 and a sense's depth one more than its SHALLOWEST path to a root, the ancestor used being the common one with the highest score (ties: the smaller summed edge count, then the lower id, the one listed first in `senses.tsv`); intrinsic information content is `1 - ln(descendants + 1) / ln(N)` over all `N` senses (descendants are all transitive hyponyms, not just children) (0 for the top of a taxonomy that holds every sense, 1 for a leaf), `Resnik` is the IC of the most informative common ancestor, `Lin` is `2 * IC(ancestor) / (IC a + IC b)` (when both ICs are 0 it scores 1 for equal senses, else 0), `JiangConrath` is `1 / (1 + IC a + IC b - 2 * IC(ancestor))`, `LeacockChodorow` is `1 - ln(nodes on the shortest path) / ln(2 * deepest depth)`, the deepest depth being the greatest depth of any sense in the inventory (not only of the pair), clamped to `[0, 1]`. Every measure is symmetric (`score(a, b)` equals `score(b, a)`) except `Containment`. `Relation::inverse` gives the stored inverse for `Hypernym`/`Hyponym` and `Meronym`/`Holonym`, and `Synonym` and `Antonym` are their own; `Related` and `Other(_)` have none, so a `related` row is found from its first sense only. `Measure` and `SenseInventory` have no `Send` or `Sync` supertrait, so `Box<dyn Measure<str>>` is not `Send`: write `Box<dyn Measure<str> + Send + Sync>` to share one (the unit-struct measures qualify).
* Higher is more similar. The associated functions `Levenshtein::distance(a: &str, b: &str) -> usize` and `DamerauLevenshtein::distance` (same signature) give the raw edit distance.
* `InventoryError` is the loading error type; `score` returns a `Verdict`, never a `Result`, with one `Reason`: `lexicon.{string,tokens,taxonomy}.<measure in snake_case>` (`PathSimilarity` is `path`; cosine is `lexicon.cosine`), or a failure id below.
* Packs: `senses.tsv` has 4 columns (key, lang, lemmas separated by `|`, gloss); `relations.tsv` has 3 (from key, relation word, to key): `dog<TAB>hypernym<TAB>animal` makes animal the hypernym of dog. An empty gloss gives `None`. `lang` goes through `LangTag::parse` and matches exactly (`en` misses `en-US`). Files are read as UTF-8 with no byte-order-mark handling (a BOM stays in the first key); columns are tab-separated and a row may end in CRLF (the `\r` is dropped, as `Pack::tsv` does); lemmas are split on `|`, trimmed and empty ones dropped; there is no escaping. The pack's `pack.toml` needs `schema = 1`, `name`, `version`, `kind`, `[provenance]` with `source`, `licence`, `credit`, and a `[[files]]` entry (`name`, `sha256`: lowercase hex SHA-256 of the raw bytes, line endings included; `semanticant_pack::sha256_hex(bytes: &[u8]) -> String` computes it) for each file. `pack.toml` sits in the opened directory; file names are relative to it. `name`, `version` and `kind` are non-empty strings (any version), `licence` is SPDX-shaped; unknown keys and unlisted files are ignored. The taxonomy measures follow the hypernym relation.
* Scores are similarities in `[0, 1]`, higher meaning more similar (`Levenshtein` is `1 - distance / longer length`; two empty strings score 1). Inputs a measure cannot compare (senses with no common ancestor, a zero vector, a length mismatch, a NaN or infinite component) score 0 with a reason (`lexicon.taxonomy.no_common_ancestor`, `lexicon.cosine.zero_vector`, `lexicon.cosine.dimension_mismatch`, `lexicon.cosine.non_finite_vector`; two empty vectors are zero vectors); nothing panics or returns an error.
* `SenseInventory` is object-safe. `Levenshtein` and the other string and token measures are unit structs deriving `Debug`, `Clone`, `Copy`, `Default`; the taxonomy measures hold a reference and so are not `Send` or `Sync` (they hold a `&dyn SenseInventory`).
* Separate dependencies: `semanticant-core` (`LangTag::parse("en")?`, which returns the canonical form, so `en-us` and `en-US` are the same tag; it fails with `CoreError`, which implements `Error`, and `LangTag` is `Display`, `Debug`, `Clone`, `Eq`, `Hash`, `Ord`, `Verdict` with public `value` and `reasons`, `Reason`) and `semanticant-pack` (`Pack::open(Path::new("dir"))?`), both at `0.2`; this crate re-exports none of them. The paths are `semanticant_core::{CoreError, LangTag, Verdict, Reason}` and `semanticant_pack::Pack`; `Pack::open` fails with `semanticant_pack::PackError`, which implements `Error`, so `?` into `Box<dyn Error>` works. `Verdict<f64>` is `value: f64` and `reasons: Vec<Reason>`, with `Debug`, `Clone` and (as `Verdict<f64>`) `PartialEq`, but not `Copy`; `Reason` has public `rule: &'static str`, `span: Option<ByteRange>` (always `None` from this crate's measures) and `note: String`, derives `Debug`, `Clone`, `PartialEq`, `Eq`, and has no `Display`. `ByteRange` is `semanticant_core::ByteRange` (`Debug`, `Copy`; `start()`, `end()` return `usize`). `use semanticant_lexicon::SenseInventory` is needed to call the trait methods; `from_pack`, `by_key` and `key` are inherent. `by_key(&str) -> Option<SenseId>`, `key(SenseId) -> Option<&str>`. `Relation` is an enum: `Synonym`, `Antonym`, `Hypernym`, `Hyponym`, `Meronym`, `Holonym`, `Related`, `Other(String)` (`Debug`, `Clone`, `Eq`, `Hash`; not `Copy` or `Ord`). `Relation::parse(&str) -> Relation` never fails; it trims and lowercases; the words are the lowercased variant names (no aliases), and unknown words become `Other`. `Cosine<E>(pub E)` owns its embedder (`Debug`, `Clone` when `E` is); a negative cosine scores 0.
* `InventoryError` is `WrongKind`, `MissingFile`, `BadRow`, `BadLang`, `DuplicateKey` or `UnknownKey`; it derives `Debug`, `Clone`, `PartialEq` and implements `Display` and `Error`. Its payloads are `WrongKind(String)` (the pack's kind as found), `MissingFile(&'static str)`, `BadRow(&'static str, usize)` (file, 1-based data row; wrong column count only, so an empty key or lemma list loads), and `BadLang` (the lang cell as written), `DuplicateKey`, `UnknownKey` with a `String` each; it is not `#[non_exhaustive]`. `MissingFile` means `senses.tsv` or `relations.tsv` is unlisted or not UTF-8; `UnknownKey`, a relation row naming a missing sense key; a relation word never errors. `InMemoryInventory` is `Debug`, `Clone`, `Send`, `Sync` and `Default` (empty); `from_pack` is the only way to fill it; it takes a `Pack` that `Pack::open` (or `Pack::from_parts`) has already checked against every listed `sha256`, so a changed file fails there with `PackError::ChecksumMismatch` and never reaches `from_pack`. Packs have no header row (blank lines and `#` lines are skipped, so a header would load as data); `senses` matches the lemma exactly and case-sensitively. `from_pack` adds the inverse links itself (hypernym/hyponym, meronym/holonym) and symmetric synonym/antonym links, so `relations` returns direct targets only and the pack needs no inverse rows. Results follow pack row order (`lemmas`, cell order); `relations` is deduplicated, `senses` and `lemmas` are not (`a|a` repeats). Taxonomy measures allow several parents and are cycle-safe.
* Edge results: token sets are `BTreeSet<String>`; `Jaccard` and `Overlap` score 1 for two empty sets, `Overlap` 0 for one empty set, `Containment` is `|A∩B| / |A|` of the first argument (so an empty first set scores 1). String measures work on Unicode scalar values, case-sensitively, with no normalisation; `Dice` uses character bigrams and compares strings under 2 characters for equality; `JaroWinkler` uses scale 0.1, a prefix cap of 4 and boosts only when the Jaro score is at least 0.7. A `SenseId` from another inventory does not panic: out-of-range ids give `None` or an empty `Vec`, in-range ones silently return another sense's data. Taxonomy measures treat an out-of-range id as an isolated sense (0 against other ids). Edition 2024, Rust 1.88.

Licence: MIT OR Apache-2.0.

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


Worked, tested example: ["Comparing strings and looking up senses" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
