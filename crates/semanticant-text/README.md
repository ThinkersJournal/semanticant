# semanticant-text

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant). Unicode normalisation (with an offset map back to the original),
case folding, word tokenisation and sentence segmentation. Every span is a byte range into the ORIGINAL text.

* No language is hard-coded: language-specific behaviour (sentence-final abbreviations, Turkic case rules) is data the caller passes in.
* Tokenisation and sentence boundaries follow UAX #29 via `unicode-segmentation`; abbreviation handling is a data-driven merge pass that records a `Reason`.
* The `Segmenter` trait lets another segmenter (for example an ICU-based one for CJK/Thai) be dropped in.

## API at a glance

Add `semanticant-text = "0.2"`; everything is at the crate root, no feature flags. Spans are `semanticant_core::Span`.

* `normalise(text: &str, form: NormForm) -> Normalised`; `NormForm` is `Nfc`, `Nfd`, `Nfkc` or `Nfkd`. `Normalised` has the public field `text: String` and `original_span(&self, out: Span) -> Option<Span>`, which maps a span of the normalised text back to the original.
* `fold(text: &str, rules: &FoldRules) -> String`; build rules with `FoldRules::new().with_override(from: char, to: &str).strip_marks(bool)` (`with_override` is how Turkic dotted and dotless i are supplied).
* `Segmenter` trait: `tokens(&self, text: &str, lang: &LangTag) -> Vec<Token>` and `sentences(&self, text, lang) -> Vec<Verdict<Span>>`. `UaxSegmenter::new()` implements it; `UaxSegmenter::with_abbreviations(AbbreviationSet)` adds the abbreviation merge, and `AbbreviationSet::from_entries(["Dr.", ...])` builds the set.
* `Token { span: Span, text: String, kind: TokenKind }`; `TokenKind` is `Word`, `Number`, `Whitespace`, `Punct` or `Symbol` (whitespace and punctuation are returned as tokens).
* No function here returns an error. All types derive `Debug`, `Clone`, `PartialEq` and `Eq` except `UaxSegmenter`, which derives `Debug`, `Clone` and `Default`.

Rule ids are in [RULES.md](RULES.md). Licence: MIT OR Apache-2.0.

Worked, tested example: ["Splitting sentences and folding case" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
