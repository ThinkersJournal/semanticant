# semanticant-cues

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant). Finds cue phrases for negation, modality and hedging in a token stream (from `semanticant-text`)
and reports each cue's SCOPE (what it applies to) with the reason the scope ended. Everything language-specific is data in a `kind = "cues"` pack:
cue phrases with kind, direction (forward/backward/none), window size and strength; scope terminators ("but", "however"); pseudo-cues that suppress a cue ("no increase");
sentence-end tokens. The engine contains no word of any language, so the same code reads English, German or Rust doc comments, depending on the pack.

Scope is a documented rule window, NegEx-style: from the cue, up to `window` tokens, stopping early at a terminator or a sentence-end token. It is a heuristic, not a parse:
it does not know syntax, so "no cough or fever" scopes both (as intended) and "no one came but we did" stops at "but" only if the pack lists it. Nothing here has been
evaluated against an annotated corpus (BioScope, NegEx test sets); treat the windows as defaults to tune.

## API at a glance

Add `semanticant-cues = "0.2"` (tokens come from `semanticant-text`, packs from `semanticant-pack`); everything is at the crate root, no feature flags.

* `CueRules::from_pack(pack: &Pack) -> Result<CueRules, CueError>` reads a `kind = "cues"` pack; `CueRules::new()` plus `with_cue(phrase, CueKind, Direction, window: usize, strength: f32)`, `with_terminator(word)`, `with_pseudo(phrase)`, `with_ends(&[&str])` builds one in code (`window` is clamped to at least 1, `strength` to `0.0..=1.0`).
* `find_cues(tokens: &[Token], rules: &CueRules) -> Vec<Verdict<Cue>>`; the `Token` type is `semanticant_text::Token`.
* `Cue { kind: CueKind, span: Span, scope: Option<Span>, strength: f32, suppressed: bool }`. `span` is the cue's byte range in the original text and `scope` the byte range it applies to. A pseudo-cue that matches is returned with `suppressed: true`, not dropped.
* `CueKind` is `Negation`, `Modality`, `Hedge` or `Other(String)`; `Direction` is `Forward`, `Backward` or `None`.
* `CueError` is this crate's only error type (pack parse and validation failures); all types derive `Debug` and `Clone`.
* Pack files: `cues.tsv` with 5 tab-separated columns (phrase, kind, direction, window, strength); optional `terminators.tsv`, `pseudo.tsv` and `ends.tsv` are read from column 0: `pseudo.tsv` takes a word or phrase, `terminators.tsv` and `ends.tsv` one token per row (a multi-word entry never matches). `kind` is `negation`, `modality`, `hedge` (any other word becomes `CueKind::Other`), case-insensitive; `strength` must be in `0.0..=1.0`.
* Matching is left to right and the longest phrase at a position wins; cue phrases, pseudo-cues and terminators match case-insensitively, sentence-end tokens exactly. Whitespace tokens are ignored. Scope starts right after the cue (before it for `Backward`) and excludes the cue; `scope` is `None` when the window is empty (reason `cues.scope.empty` or `cues.scope.text_edge`).
* Getting the inputs: `Pack::open(Path::new("dir"))?` from `semanticant-pack`; tokens from `semanticant_text::{UaxSegmenter, Segmenter}` (`UaxSegmenter::new().tokens(text, &lang)`); `Span`, `Verdict` and `LangTag` from `semanticant-core`. This crate re-exports none of them (add `semanticant-core`, `-text` and `-pack` at `0.2`). Build a `LangTag` with `LangTag::parse("en")?` or `"en".parse()?` (error `semanticant_core::CoreError`). `Pack::open` fails with `semanticant_pack::PackError`, which does not convert into `CueError`; `Box<dyn Error>` takes both. `Span` has `start()` and `end()` (byte offsets, end exclusive) and `slice(text) -> Option<&str>`; its fields are private.
* `Verdict<Cue>` has two public fields, `value` and `reasons: Vec<Reason>`; `Reason` is `{ rule: &'static str, span: Option<ByteRange>, note: String }`, and `rule` is the reason id. Unless the direction is `None` (then `scope` is `None` and there is no scope reason), the reason the scope ended is the last reason, with a `cues.scope.*` id (`text_edge`, `sentence_end`, `terminator`, `window`, `empty`), and a match carries `cues.cue.match` (and `cues.cue.suppressed_pseudo` when suppressed; a suppressed cue still gets its scope and scope reason, computed as usual). `Cue` has no reason field.
* `CueRules` builders take and return `self`; phrases and words are `&str` (phrases split on whitespace and lowercased, terminators lowercased, sentence-end tokens kept exact); a terminator or end is compared with a single token, so a multi-word one never matches; `with_ends` replaces the default ends (`. ! ? ; 。 ！ ？`); `CueRules::new()` equals `default()`. `CueKind` derives `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`; `Direction` also `Copy`; `Cue` derives `Debug`, `Clone`, `PartialEq`; fields are public and nothing is `#[non_exhaustive]`. Write `Direction::None` in full (a glob import would shadow `Option::None`).
* `CueError` is `WrongKind(String)`, `MissingFile(&'static str)`, `BadRow(&'static str, usize, &'static str)` (file, 1-based data row, problem), where `WrongKind` holds the pack's actual kind; it implements `Display`, `std::error::Error`, `PartialEq` and `Eq`.
* A pack also needs a `pack.toml` manifest ([format](https://github.com/ThinkersJournal/semanticant/tree/main/crates/semanticant-pack#readme)).
* Pack files: no header row; blank lines and lines starting with `#` are skipped; `direction` must be exactly `forward`, `backward` or `none`; phrase words are space-separated; the optional files may be absent; the pack needs no `lang`. A phrase matches when each of its words equals the lowercased text of consecutive non-whitespace tokens. A cue is suppressed when it lies wholly inside a pseudo-cue match. Output is in text order by cue start, only a cue's own tokens are consumed, so a cue inside another cue's scope is still found and scopes may overlap. From a pack, `CueKind::Other` holds the trimmed, lowercased word; `with_cue` stores the `CueKind` you pass unchanged.

Format and reason ids: [RULES.md](RULES.md). Licence: MIT OR Apache-2.0.

Worked, tested example: ["Finding cues" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
