# Fresh-eyes reader trial, round 11 (the six READMEs at `019494d`)

Same prompt and pipeline as round 10 (reader told not to list what the README states; fresh Sonnet reader per crate that sees only
its README and writes its own list; separate Sonnet adjudicator per crate against the source and the published `ant-trace` 0.1.1).
Raw counts are comparable with round 10 only, not round 9.

## Counts

| Crate | Reader raw | REAL | NOT-A-GAP | DUPLICATE | GUESS-OPEN |
|-------|-----------|------|-----------|-----------|------------|
| core | 10 | 1 | 9 | 0 | 0 |
| text | 14 | 0 | 14 | 0 | 0 |
| pack | 10 | 0 | 10 | 0 | 0 |
| lexicon | 17 | 10 | 7 | 0 | 0 |
| value | 9 | 0 | 8 | 0 | 1 |
| cues | 7 | 1 | 6 | 0 | 0 |
| **all** | **67** | **12** | 54 | 0 | 1 |

12 + 54 + 1 = 67. REAL by crate 1/0/0/10/0/1; by kind BEHAVIOUR 11, SIGNATURE 1. Round 10 was 5 (BEHAVIOUR 4, DERIVE/TRAIT 1).
The count rose and the kinds differ: not converged, and the stop rule (0 REAL, or two equal counts of one kind) is not met.

## The 12, and what was done

The adjudicators' labels are model output; each REAL was read against the source before a sentence was written.

| Crate | Gap | Sentence and test (all in `tests/round9.rs`) |
|-------|-----|----------------------------------------------|
| core 3 | error payloads (Date, Licence, DuplicateFile, UnsupportedSchema) | payload is the whole input / name / schema number; `error_payloads_are_the_whole_offending_input` |
| cues 4 | `Pack::tsv` does not trim cells | terminator and end cells are not trimmed (a cue or pseudo phrase is split into words); `terminator_and_end_cells_are_not_trimmed_but_cue_and_pseudo_phrases_are_split_on_spaces` |
| lexicon 1-7 (one family) | no formulas: DamerauLevenshtein variant, Dice, Overlap, intrinsic IC, normalisation of Jiang-Conrath and Leacock-Chodorow, path and Wu-Palmer, the Lin zero-IC case | one README sentence listing each measure's computation, with the formulas in the rustdoc (pm-ants's scope call); `string_and_token_measure_formulas`, `taxonomy_measure_formulas` |
| lexicon 10 | `Related` and `Other(_)` have no inverse | stated; `related_and_other_relations_have_no_inverse_but_synonym_and_antonym_are_symmetric` |
| lexicon 14 | `Measure` and `SenseInventory` have no `Send` supertrait | stated; `a_shared_measure_needs_send_and_sync_spelled_out` |
| lexicon 15 | every measure but `Containment` is symmetric | stated; `every_measure_is_symmetric_except_containment` (strings, tokens, taxonomy; cosine not tested) |

Red first: with Overlap dividing by the larger set, with Jiang-Conrath as `1 / (2 + d)`, with Dice's multiset count removed, with `Related` given an
inverse, with terminator cells trimmed, and with the `DuplicateFile` payload emptied, the named tests failed (the first three in
the two formula tests). The Lin zero-IC case is stated, but only the equal case can be pinned: two distinct senses of IC 0 cannot be built
(it needs each to be the top of a taxonomy holding the other). The symmetry and `Send` tests have no mutation.

## Spot-check of NOT-A-GAP labels (asked by pm-ants), by running code

At `019494d`, `UaxSegmenter::with_abbreviations(["U.S"])`: "I live in the U.S." gives one sentence with `text.sentence.uax29`, and "I live
in the U.S. in May" also `uax29` (an abbreviation not followed by a segment keeps the plain reason), "I live in the U.S. It is big." gives
`text.sentence.abbreviation`; `tokens` equal with and without the set (text 8: as labelled); `default()` equals `new()` (text 11: as labelled).
Text 10 was labelled "README line 18 implied": the behaviour is as labelled, but the README does not state it, so it is a gap kept
open by the adjudicator's reading, not a settled one. Pack 8 (symlinked pack directory): not run; `Pack::open` checks
only the files inside the directory with `symlink_metadata`, so the directory itself is followed (pack.rs:38-47, read, not run).
4 of the 54 were checked this way; the other 50 stand on the adjudicators' labels.
