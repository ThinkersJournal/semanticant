# semanticant-text

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant). Unicode normalisation (with an offset map back to the original),
case folding, word tokenisation and sentence segmentation. Every span is a byte range, and can be mapped back to the original text after normalisation.

* No language is hard-coded: language-specific behaviour (sentence-final abbreviations, Turkic case rules) is data the caller passes in.
* Tokenisation and sentence boundaries follow UAX #29 via `unicode-segmentation`; abbreviation handling is a data-driven merge pass that records a `Reason`.
* The `Segmenter` trait lets another segmenter (for example an ICU-based one for CJK/Thai) be dropped in.

## API at a glance

Add `semanticant-text = "0.2"`; everything is at the crate root, no feature flags. Spans are `semanticant_core::Span`.

* `normalise(text: &str, form: NormForm) -> Normalised`; `NormForm` is `Nfc`, `Nfd`, `Nfkc` or `Nfkd`. `Normalised` has the public field `text: String` and `original_span(&self, out: Span) -> Option<Span>`, which maps a span of the normalised text back to the original.
* `fold(text: &str, rules: &FoldRules) -> String`; build rules with `FoldRules::new().with_override(from: char, to: &str).strip_marks(bool)` (`with_override` is how Turkic dotted and dotless i are supplied).
* `Segmenter` trait: `tokens(&self, text: &str, lang: &LangTag) -> Vec<Token>` and `sentences(&self, text, lang) -> Vec<Verdict<Span>>`. `UaxSegmenter::new()` implements it; `UaxSegmenter::with_abbreviations(AbbreviationSet) -> UaxSegmenter` (an associated constructor, not a method on `new()`) adds the abbreviation merge, and `AbbreviationSet::from_entries(["Dr.", ...])` builds the set.
* `Token { span: Span, text: String, kind: TokenKind }`; `TokenKind` is `Word`, `Number`, `Whitespace`, `Punct` or `Symbol` (whitespace and punctuation are returned as tokens). `Word` has a letter; otherwise `Number` has a numeric character; `Punct` is only ASCII punctuation (including `$`, `+`, `=`), U+2000–U+206F or U+3000–U+303F; the rest is `Symbol`.
* Each sentence verdict has at least one `Reason`. Unmerged: rule `text.sentence.uax29`, no span. Merged across an abbreviation: instead one `text.sentence.abbreviation` per removed break, spanning the abbreviation without its final dot.
* No function here returns an error or panics on valid input; empty text gives empty results. `NormForm`, `TokenKind`, `Normalised`, `Token`, `FoldRules` and `AbbreviationSet` derive `Debug`, `Clone`, `PartialEq`, `Eq` (`NormForm` and `TokenKind` also `Copy`; `FoldRules` and `AbbreviationSet` also `Default`); none derives `Hash`. `UaxSegmenter` derives `Debug`, `Clone` and `Default`. `UaxSegmenter` is also `Send` and `Sync`. Nothing is `#[non_exhaustive]`.
* `semanticant-core` is a separate dependency (`0.2`; this crate re-exports none of `Span`, `LangTag`, `Verdict`, `Reason`). `Span::new(start, end) -> Result<Span, CoreError>` (`usize` offsets; `start > end` is an error) with `start()`, `end()`, `len() -> usize`, `slice(&str) -> Option<&str>`; `Span` is `Copy`, `Debug`, `Eq`, `Hash` and `Ord`; `semanticant_core::CoreError` implements `Debug`, `Display` and `std::error::Error`; `LangTag::parse("en-GB")?` (or `LangTag::UNDETERMINED`, the string `"und"`, passed as `&LangTag::parse(LangTag::UNDETERMINED)?`), where `parse(&str) -> Result<LangTag, CoreError>` and `LangTag` is `Debug`, `Clone`, `Eq`, `Hash`, `Ord` and `Display`; `Verdict<T>` has public `value: T` and `reasons: Vec<Reason>`; `Reason` (`Debug`, `Clone`, `Eq`; no `Display`) has public `rule: &'static str`, `span: Option<semanticant_core::ByteRange>` (`start()`, `end()`, no `slice`) and `note: String`.
* Spans are relative to the string you pass: `tokens` and `sentences` take any `&str` (original or normalised) and `Token.text` is the slice of that input. To report original offsets for normalised input, map each span through `Normalised::original_span` (byte offsets in, byte offsets out; `None` for an empty or out-of-range span; otherwise the union of every grapheme cluster it touches).
* `FoldRules` builders take and return `self`. An override replaces the default case fold for that character (`to` is emitted as given and may be several characters). The default fold is lowercasing plus `ß`/`ẞ` → `ss`, `ς` → `σ` and `ſ` → `s`, not full Unicode case folding. `strip_marks(true)` composes to NFC, applies overrides (so one keyed on `İ` matches), then decomposes each other character to NFD, drops combining marks and recomposes the result to NFC. `AbbreviationSet::from_entries<I: IntoIterator<Item = S>, S: AsRef<str>>(entries) -> AbbreviationSet` matches case-insensitively, ignores trailing dots (keeps interior ones, so `e.g` matches), drops empty entries; `new()` is the empty set. `Segmenter` is object-safe and has no `Send`/`Sync` bound.

Rule ids are in [RULES.md](RULES.md). Licence: MIT OR Apache-2.0.

Worked, tested example: ["Splitting sentences and folding case" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
