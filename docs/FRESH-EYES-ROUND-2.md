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
| 3 | `6856b5f` | 21 | 19 | 20 | 22 | 25 | 25 | 132 | 63 (8/8/8/13/16/10) | 67 | 2 | 0 |
| 4 | `198bb7e` READMEs | 16 | 13 | 11 | 17 | 20 | 16 | 93 | 59 (7/8/10/12/15/7) | 34 | 0 | 0 |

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

Round 4 read the READMEs after the round-3 fixes: 59 verified REAL. The trial stops here, with the
count treated as flat (63, then 59): each round's fixes expose finer questions (derives, accessor
types, edge inputs), and no item is GUESS-OPEN. This is a judgement, not zero gaps: most of the 59 are
still open. Fixed from them: the relation direction, the Resnik exception to "1 meaning identical" and
empty glosses (lexicon), and a pointer to the `pack.toml` format (cues).

One real README error found by an adjudicator and fixed: the lexicon README said Resnik is "in raw IC
units"; the code's intrinsic IC is in `[0, 1]`.
