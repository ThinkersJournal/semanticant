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
* `CueError` is the only error type (pack parse and validation failures); all types derive `Debug` and `Clone`.

Format and reason ids: `RULES.md`. Licence: MIT OR Apache-2.0.

Worked, tested example: ["Finding cues" in the repository README](https://github.com/ThinkersJournal/semanticant#readme) (it runs as a doctest in CI).
