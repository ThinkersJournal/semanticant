# Fresh-eyes reader trials, rounds 1 and 2 (README only, six crates)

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

REAL by crate is listed core/text/pack/lexicon/value/cues. Round 1 READMEs named almost no type or
signature. Round 1 fixes: an "API at a glance" section in each README (signatures and variants read
from the source), `RULES.md` links, a corrected Resnik sentence. Round 2 gaps are mostly smaller
(error payloads, derives, edge cases, which crate a type comes from); the count fell from 101 to 79 REAL
but is not zero, and the reader's raw count did not fall much because each fix exposes finer questions.
Round 3 follows the round-2 fixes (README at the commit named in the PR body).

One real README error found by an adjudicator and fixed: the lexicon README said Resnik is "in raw IC
units"; the code's intrinsic IC is in `[0, 1]`.
