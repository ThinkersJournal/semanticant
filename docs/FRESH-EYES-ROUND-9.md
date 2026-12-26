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
| core | 57 | 0 | 54 | 3 | 0 |
| text | 46 | 2 | 43 | 1 | 0 |
| pack | 48 | 3 | 40 | 2 | 3 |
| lexicon | 36 | 4 | 31 | 1 | 0 |
| value | 45 | 4 | 40 | 1 | 0 |
| cues | 45 | 2 | 42 | 1 | 0 |
| **all** | **277** | **15** | 250 | 9 | 3 |

Each row adds up to its raw count; 15 + 250 + 9 + 3 = 277. REAL by crate in the order of the
round-8 row (core/text/pack/lexicon/value/cues): 0/2/3/4/4/2 (round 8: 0/3/2/2/4/3, total 14).

REAL by kind: BEHAVIOUR 7, DERIVE/TRAIT 4, ERROR 2, SIGNATURE 1, EXAMPLE 1 (total 15).

The stop rule (0 verified REAL, or two equal counts of the same kind) is not met: 15 is not 0, and
round 8 was not tallied by kind. The cap of 8 rounds was already reached, so this is a read of the
fixes and nothing more; the README fixes below are not yet made.

## The 15 REAL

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
| cues | 21 | BEHAVIOUR | when `cues.scope.empty` and when `cues.scope.text_edge` is the reason of an empty scope |
| cues | 43 | DERIVE/TRAIT | `Send`/`Sync` of `CueRules` |

The lane checked five of these against the README text and the source (text 7, value 41, value 37's
README side, cues 21, lexicon 12): the README does not state each, and `FoldRules` derives `Default`
(`fold.rs:6`) and `semanticant-value` lowercases with `to_lowercase` (`dates.rs:55`). The other ten
are the adjudicators' labels, not re-read by the lane.

## What this round does not establish

- The reader and adjudicator reports are model output. The gap lists the adjudicators saw are the
  lane's one-line paraphrase of each reader's report (the reader's full wording is not kept), so a
  label is a label on the paraphrase.
- The core adjudicator could not read `ant-trace` 0.1.1 (not in the cargo registry on this machine)
  and read a sibling checkout of unknown version for core gaps 4, 15, 16, 34, 38 and 46; the lexicon
  adjudicator did not check `Verdict`'s derives either. Core's 0 REAL rests partly on that.
- Round 9's raw counts (277) are not comparable with round 8's (64): the readers were told to list
  every guess and returned far longer lists, most of which the README already answers.
- Three pack gaps are GUESS-OPEN (34 kinds used by other crates, 36 `abbr.tsv` layout, 42 BOM in
  `pack.toml` depends on the `toml` crate).
- 15 of the 277 are REAL; the README fixes for them are not made in this file's commit.
