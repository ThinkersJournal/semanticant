# Fresh-eyes reader trials, rounds 1 to 8 (README only, six crates)

Method: a fresh Sonnet reader (model pinned; never Opus) was given only one crate README, told not to
run anything or open any other file, and listed every name, path, signature, type, trait, derive,
feature or behaviour it would have had to guess to write a program. A separate Sonnet adjudicator per
crate then checked each reported gap against the README the reader saw and the crate source and
labelled it REAL (README lacks it, code answers it), NOT-A-GAP (README states it, or no program needs
it), DUPLICATE or GUESS-OPEN (the code leaves it open). The adjudicators are model output: the lane
re-read 12 round-1 verdicts itself (2 per crate): 11 matched; the mismatch was `semanticant-cues` gap 2
(labelled GUESS-OPEN, but the code answers it: no crate has a `[features]` section), so GUESS-OPEN items
about Cargo metadata undercount REAL.

| Round | README at | core | text | pack | lexicon | value | cues | raw | REAL | NOT-A-GAP | DUPLICATE | GUESS-OPEN |
|-------|-----------|------|------|------|---------|-------|------|-----|------|-----------|-----------|------------|
| 1 | `2b577f5` | 20 | 19 | 15 | 20 | 24 | 20 | 118 | 101 (16/16/13/17/21/18) | 5 | 4 | 8 |
| 2 | `22fb725` | 24 | 14 | 20 | 23 | 15 | 18 | 114 | 79 (10/12/15/16/13/13) | 32 | 3 | 0 |
| 3 | `6856b5f` | 21 | 19 | 20 | 22 | 25 | 25 | 132 | 63 (8/8/8/13/16/10) | 67 | 2 | 0 |
| 4 | `198bb7e` READMEs | 16 | 13 | 11 | 17 | 20 | 16 | 93 | 59 (7/8/10/12/15/7) | 34 | 0 | 0 |
| 5 | `6e13ac4` READMEs | 7 | 14 | 17 | 10 | 13 | 20 | 81 | 39 (2/5/6/9/7/10) | 42 | 0 | 0 |
| 6 | `9d90aff` READMEs | 10 | 9 | 8 | 17 | 20 | 17 | 81 | 24 (0/5/4/6/4/5) | 57 | 0 | 0 |
| 7 | `b300457` READMEs | 7 | 8 | 10 | 8 | 12 | 9 | 54 | 17 (0/4/2/1/7/3) | 37 | 0 | 0 |
| 8 | `8adf08a` READMEs | 8 | 7 | 9 | 15 | 10 | 15 | 64 | 14 (0/3/2/2/4/3) | 49 | 1 | 0 |

REAL by crate is listed core/text/pack/lexicon/value/cues. Round 1 READMEs named almost no type or
signature. Round 1 fixes: an "API at a glance" section in each README (signatures and variants read
from the source), `RULES.md` links, a corrected Resnik sentence. Round 2 gaps are mostly smaller
(error payloads, derives, edge cases, which crate a type comes from); the count fell from 101 to 79 REAL
but is not zero, and the reader's raw count did not fall much because each fix exposes finer questions.
Round 3 was adjudicated later from the reports recovered out of the subagent transcripts, with the
round-2 adjudicator brief unchanged, against the README the readers saw. Verified REAL: 101, 79, 63.
That is neither zero nor flat, so the stopping rule (stop at 0 verified REAL, or flat over two rounds;
at most 5 rounds before a report to pm-ants) calls for round 4. The lane checked 2 verdicts per crate
against the source (12): all matched the code. One label disagrees across rounds: `semanticant-text`
round-3 gap 7 (`with_abbreviations` is an associated function) is REAL there and NOT-A-GAP in round 2.

Before round 3 was adjudicated, four round-2 REAL gaps were found still open and were fixed (`228bcc9`).
The same pass changed two behaviours, each pinned by a test: a `fold` override applies under
`strip_marks(true)`, and `parse_times` returns no time for `13:05 pm`. It also corrected README
sentences (cues terminators and ends are single tokens; `Direction::None` has no scope reason).

Rounds 4 to 8 each read the READMEs after the previous round's fixes: 59, 39, 24, 17 and 14 verified
REAL. The trial stopped at the cap of 8 rounds with 14 verified REAL, not 0. Of the round-8 14, 12 were
fixed (`8bf7992`) and 2 are held for a maintainer decision. The round-8 fixes were not read by a
further reader. Verdicts after round 4 are model output that the lane spot-checked only in part.

One real README error found by an adjudicator and fixed: the lexicon README said Resnik is "in raw IC
units"; the code's intrinsic IC is in `[0, 1]`.
