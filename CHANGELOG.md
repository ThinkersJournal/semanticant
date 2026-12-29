# Changelog

One version for the whole project. Pre-1.0: a breaking change bumps the second number.

## Unreleased

- `easyants-card.toml`: a shorter sentence and a ten-line-or-less excerpt; `examples/quickstart.rs` shows the first use at the top, with its in-memory pack in a helper below.

## 0.2.3 - 2026-12-29 (allocated by pm-assist; docs and tests, not breaking)

- CI: `actions/checkout` v4 to v7.
- `examples/quickstart.rs` builds its word list in memory, so it runs after `cargo add semanticant-value semanticant-pack` with no pack files (the published crates ship none).

## 0.2.2 - 2026-12-28 (allocated by pm-assist; docs and tests, not breaking)

- Docs and tests only: the `semanticant-lexicon` and `semanticant-value` READMEs state more of their behaviour, each pinned by `tests/round9.rs`.

## 0.2.1 - 2026-12-27 (allocated by pm-assist; fixes and docs, not breaking)

- Docs: each `semanticant-*` README gains an "API at a glance" section from fresh-eyes reader trials (`docs/FRESH-EYES-ROUND-2.md`).
- Manifest floors raised to the current releases: `sha2` 0.11.3, `toml` 1.2.3, `unicode-segmentation` 1.14.0 and `jiff` 1.1.1 (`Cargo.lock` already resolved them; workspace tests pass `--locked`, 35 ok lines, 0 failed). `unicode-segmentation` 1.14.0 moves its Unicode data from version 17.0.0 to 18.0.0, so word and sentence boundaries of `semanticant-text` can differ for characters added or re-classified in Unicode 18; no test pins a result for a character added in 18 (the tests use older characters such as U+1F600).
- `semanticant-text`: a `fold` override applies under `strip_marks(true)`, including one keyed on a composed character; the whole result is NFC-composed, the override's text included.
- `semanticant-value`: `parse_times` returns no time for an out-of-range time such as `13:05 pm` or `24:10:30`.
- `semanticant-value`: `parse_numbers` skips a spelled number whose total is outside `Decimal`'s range.
- `semanticant-lexicon`: `WuPalmer` scores are in `[0, 1]`, and a sense with itself scores 1.
- `semanticant-lexicon`: `Cosine` scores 0 with `lexicon.cosine.non_finite_vector` for a NaN or infinite component.
- `semanticant-cues`: `CueRules::with_cue` stores a NaN strength as 0.0.
- `semanticant-pack`: `Pack::open` returns `Symlink` for a listed file that is a symlink or is reached through a symlinked subdirectory.
- `semanticant-pack`: The earlier wording ("no path escapes", "symlinks are refused") was incorrect; it now says a listed name with `..` or an absolute path is refused, as is a listed file that is a symlink or reached through a symlinked subdirectory; `pack.toml` and the pack directory are not checked.
- `semanticant-core`: The earlier wording ("Reason rule ids are listed in `RULES.md`") was incorrect; it now says `RULES.md` has the rule-id convention and each tool crate lists its ids in its own.
- `semanticant-text`: The earlier wording ("Every span is a byte range into the ORIGINAL text") was incorrect; it now says every span is a byte range, and can be mapped back to the original text after normalisation.

## 0.2.0 - 2026-12-26 (allocated by pm-assist; Breaking: pre-1.0 minor bump)

- **Breaking:** `Reason` and `Verdict` move to the shared `ant-trace` crate; `semanticant-core` re-exports them with `ByteRange`. `Reason::span` is `Option<ByteRange>` (no `slice`; see `UPGRADING.md`); `Reason::at` takes `impl Into<ByteRange>`; `impl From<Span> for ByteRange` added. Depends on `ant-trace` 0.1.1 from crates.io.
- Docs and tests only: `semanticant-core` README gains a doctested data-pack manifest section (cold-reader trial: no gaps); `semanticant-pack` README names its accessors (bytes, text, TSV; there is no JSON Lines reader) and a new test pins that a symlinked listed file is refused (proved red with the refusal disabled). `semanticant-value` gains a test that every reason of a found time, number or quantity carries the found span (red on four hand breaks); `semanticant-core` gains `tests/readme_claims.rs`; new `docs/FRESH-EYES-TRIAL.md`, `docs/README-CLAIMS.md` and `docs/MUTATION-reason-span.md`.

## 0.1.11 - 2026-12-25 (allocated by pm-assist; docs and tests, not breaking)

- Docs and tests only: `semanticant-value` README gains a generated unit table, the `convert` rounding rule (28 decimal places) and `?` into `Box<dyn Error>`, each pinned by `tests/readme_claims.rs`; mutation records for cues and lexicon now state their timeout baselines and limits.

## 0.1.10 - 2026-12-24 (allocated by pm-assist; tests and docs only, not breaking)

- Tests and docs only: three tests that kill cargo-mutants survivors in `-core`, `-cues` and `-lexicon`; `docs/MUTATION-semanticant-{core,text,cues,pack}.md` record the runs and `-lexicon` is updated. No library code change.

## 0.1.9 - 2026-12-23 (allocated by pm-assist; tests and docs only, not breaking)

- Tests only: `tests/api.rs` in `-core`, `-text`, `-pack` and `-cues` pins every public item by name (error paths first); no library code change. README: crate table links each crate's README; a doctested cues example (`-text`, `-cues`, `-core`, `-pack`).
- Tests and docs only: `semanticant-lexicon/tests/boundaries.rs` (7 tests) kills cargo-mutants survivors; `docs/MUTATION-semanticant-lexicon.md` records the run.

## 0.1.8 - 2026-12-21 (allocated by pm-assist; docs only, not breaking)

- Docs only: README Quickstart (Cargo.toml snippet, `parse_numbers`, `parse_dates`, loading a pack, where packs come from), checked as a doctest through `semanticant-examples`; the mutation record marks its two pending survivors as killed.

## 0.1.7 (allocated by pm-assist 2026-12-20; tests and docs only)

- Tests and docs only: `tests/boundaries.rs` (15 tests) kills cargo-mutants survivors in `-value`; `docs/MUTATION-semanticant-value.md` records the run.

## 0.1.4

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## 0.1.6 (allocated by pm-assist 2026-12-19; additive, not breaking)

- `semanticant-value`: `CalendarRules::with_connector` and an optional `connectors.tsv` in calendar packs: a connector word may sit between day, month and year of a day-first textual date (`3 de marzo de 2026`). Additive: with no connectors, parses are unchanged. `packs/es/calendar/` uses it.
- Card: `example_lines = [2, 10]` hides the repo-root comment; lockfile updated to latest.

## 0.1.5 (allocated by pm-assist 2026-12-17; additive, not breaking)

- `packs/fr/calendar/`: French month names and ordinal suffixes (self-authored, checksummed), with a load test that checks the parsed year, month and day.
- `packs/fr/cues/`: French negation, modality and hedge cues with terminators and pseudo-cues (self-authored, checksummed), with a scope-and-suppression load test.
- `packs/es/cues/`: Spanish negation, modality and hedge cues with terminators and pseudo-cues (self-authored, checksummed), with a scope-and-suppression load test. No `es/calendar` yet: `3 de marzo de 2026` needs a connector word the date parser does not accept.
- `semanticant-lexicon`: `DamerauLevenshtein` string measure (restricted / optimal string alignment: an adjacent swap is one edit).
- `packs/de/units/`: German units pack with a load test.
- `HANDOFF.md` is no longer tracked (working note); serde 1.0.230.

## 0.1.3

- `easyants-card.toml` and `examples/quickstart.rs` (built by CI through the unpublished `semanticant-examples` crate); README states the real publish status.
- Added `LeacockChodorow` (normalised to [0, 1]) to `semanticant-lexicon`'s taxonomy measures.

## 0.1.2

- `packs/en/`: self-authored English packs (number-words, units, calendar, cues) with real checksums; `.gitattributes` keeps them byte-exact. Tests load them, and a flipped byte is refused.
- Added `semanticant-cues`: negation, modality and hedge cues with scope windows, terminators and pseudo-cue suppression, all from packs; each cue carries the reason its scope ended.
- Added `JiangConrath` (intrinsic-IC distance, scored `1/(1+d)`) to `semanticant-lexicon`'s taxonomy measures.
- Added `semanticant-value`: numbers (digits and spelled-out), quantities with units and exact conversion, partial dates (ambiguous numeric dates return every reading) and times of day, all driven by packs, every result with reasons.

## 0.1.1
- Added `semanticant-text`: normalisation with an offset map, case folding, UAX #29 tokens and sentences with a data-driven abbreviation merge.
- Added `semanticant-pack`: `pack.toml` parser and loader that verifies every file's SHA-256 and refuses packs without licence and source.
- Added `semanticant-lexicon`: `SenseInventory` + pack-backed `InMemoryInventory`; string, token-set, taxonomy (path, Wu-Palmer, Resnik, Lin) and cosine-over-caller-embedder measures, every score with reasons.
- Added `deny.toml` and the `deny` CI job.

## 0.1.0
- First release: `semanticant-core` (`Span`, `LangTag`, `Reason`, `Verdict`, `Provenance`, pack `Manifest`).
