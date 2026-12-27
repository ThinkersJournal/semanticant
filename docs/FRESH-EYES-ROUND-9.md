# Fresh-eyes reader trial, round 9 (the six READMEs at `00cd0ee`)

Round 9 reads the README text after the round-8 fixes and every README change up to `00cd0ee`
(rounds 1 to 8 are in `FRESH-EYES-ROUND-2.md`; round 8 stopped at its cap with 14 verified REAL, and
its fixes had not been read by anyone). This round is a read of those fixes, not a claim that the
trial has converged.

Method as in rounds 1 to 8: one fresh Sonnet reader per crate (model pinned, never Opus), given only
that crate's README (extracted with `git show 00cd0ee:crates/semanticant-<crate>/README.md`), told to
open nothing else and to list every name, path, signature, type, trait, derive, feature, error
payload or behaviour it would have had to guess. A separate Sonnet adjudicator per crate then
labelled each reported gap REAL / NOT-A-GAP / DUPLICATE / GUESS-OPEN against the README the reader
saw and the crate source, and gave each REAL a kind.

## Counts

| Crate | Reader raw | REAL | NOT-A-GAP | DUPLICATE | GUESS-OPEN |
|-------|-----------|------|-----------|-----------|------------|
| core | 57 | 1 | 52 | 4 | 0 |
| text | 46 | 2 | 43 | 1 | 0 |
| pack | 48 | 3 | 40 | 2 | 3 |
| lexicon | 36 | 4 | 31 | 1 | 0 |
| value | 45 | 4 | 40 | 1 | 0 |
| cues | 45 | 2 | 42 | 1 | 0 |
| **all** | **277** | **16** | 248 | 10 | 3 |

Each row adds up to its raw count; 16 + 248 + 10 + 3 = 277. REAL by crate in the order of the
round-8 row (core/text/pack/lexicon/value/cues): 1/2/3/4/4/2 (round 8: 0/3/2/2/4/3, total 14). The core row is the
second adjudication: the first read a sibling `ant-trace` checkout and gave 0 REAL; the second used the published
`ant-trace` 0.1.1 source (unpacked from crates.io into its own empty directory), found no README statement
contradicted by it, and found one REAL (core 50).

REAL by kind: BEHAVIOUR 8, DERIVE/TRAIT 4, ERROR 2, SIGNATURE 1, EXAMPLE 1 (total 16).

Round 8 by kind: its record keeps counts per crate (0/3/2/2/4/3 = 14) but not the 14 gaps, so a tally by kind cannot be
read from it. From the diff of its fixes (`8bf7992`, 12 of the 14) the lane classes them roughly as BEHAVIOUR 10,
NAME 1, SIGNATURE 1; the 2 held gaps are not named anywhere. That is the lane's reading of a diff, so the two rounds
compare only loosely.

The stop rule (0 verified REAL, or two equal counts of the same kind) is not met: 16 is not 0, and
round 8 was not tallied by kind. The cap of 8 rounds was already reached, so this is a read of the
fixes and nothing more; the README fixes below are not yet made.

## The 16 REAL

| Crate | # | Kind | Gap |
|-------|---|------|-----|
| text | 7 | BEHAVIOUR | the README never says `strip_marks` defaults to `false` (`FoldRules` derives `Default`) |
| text | 31 | DERIVE/TRAIT | `Send`/`Sync` is stated only for `UaxSegmenter`, not `Token`, `Normalised`, `FoldRules`, `AbbreviationSet` |
| pack | 9 | EXAMPLE | the `url` key of `[provenance]` is never shown or named as a TOML key |
| pack | 15 | ERROR | what the `String` of a `CoreError` variant holds (the offending input) is not stated |
| pack | 39 | BEHAVIOUR | the exact SPDX shape grammar for `licence` is not stated |
| lexicon | 12 | SIGNATURE | `sha256_hex`'s return type is not stated in this README (it is in the pack README) |
| lexicon | 18 | ERROR | what the `String` of `WrongKind` and `BadLang` holds |
| lexicon | 25 | BEHAVIOUR | a sense scored against itself is 1 except under Resnik (its IC) |
| lexicon | 33 | DERIVE/TRAIT | `Measure` is object-safe (`Box<dyn Measure<str>>`) |
| value | 17 | BEHAVIOUR | a `Quantity` span covers the number and its unit |
| value | 34 | DERIVE/TRAIT | `Send`/`Sync` of the rules and table types |
| value | 37 | BEHAVIOUR | a digit span includes its leading sign; a sign after an alphanumeric is not taken (`x-5`) |
| value | 41 | BEHAVIOUR | case-insensitive matching uses Unicode `to_lowercase`, not ASCII only |
| cues | 21 | BEHAVIOUR | when `cues.scope.empty` and when `cues.scope.text_edge` is the reason of an empty scope (`text_edge` for a `Backward` cue on the first token, `find.rs:73-80`; `empty` from `scan()` otherwise) |
| core | 50 | BEHAVIOUR | two empty spans never overlap, even equal ones; an empty span at the end of another does not overlap it |
| cues | 43 | DERIVE/TRAIT | `Send`/`Sync` of `CueRules` |

The lane checked each of the 16 against the README text and the source or a test: `Send`/`Sync` (text 31, value 34,
cues 43) by a compile-time assertion that passes; the others by reading the source or by a test that passes
(`round9.rs` in each crate) and fails under a mutation of the behaviour it pins (below). One earlier claim of the lane
was wrong and is retracted: it first read cues 21 as a README error (the README said `empty` or `text_edge`, which
is true); `find.rs:73-80` gives a `Backward` cue on the first token `text_edge` without a scope.

## Fixes (branch `readme-fixes-r9`)

One README sentence per gap and one test file per crate (`crates/semanticant-<crate>/tests/round9.rs`). Red first:
each behaviour and error test was run against a copy with one mutation applied and failed there (core `overlaps`
`<` to `<=`; text `strip_marks` condition negated; pack `url` key dropped, `InvalidLicence` payload emptied, `WITH` removed;
lexicon `BadLang` payload emptied, Lin scaled by 1.9; value months lowercased as ASCII, quantity span start moved, `+`
dropped from the sign list; cues first-token `text_edge` renamed). The `Send`/`Sync` and object-safety tests are
compile-time claims with no mutation.

## What this round does not establish

- The reader and adjudicator reports are model output. The gap lists the adjudicators saw are the
  lane's one-line paraphrase of each reader's report (the reader's full wording is not kept), so a
  label is a label on the paraphrase.
- The first core adjudication read a sibling `ant-trace` checkout of unknown version; it was redone against the
  published 0.1.1 source (see the counts). The lexicon adjudicator did not check `Verdict`'s derives.
- Round 9's raw counts (277) are not comparable with round 8's (64): the readers were told to list
  every guess and returned far longer lists, most of which the README already answers.
- Three pack gaps are GUESS-OPEN (34 kinds used by other crates, 36 `abbr.tsv` layout, 42 BOM in
  `pack.toml` depends on the `toml` crate).
- 16 of the 277 are REAL. Round 10 (a read of these fixes) is not yet run.
