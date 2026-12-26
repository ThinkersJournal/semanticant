# Mutation record: semanticant-cues

cargo-mutants over `semanticant-cues`, first run `--no-shuffle -j 1` on main before `tests/api.rs` existed, with the crate's own tests only; per-mutant timeout auto-set to 20 s. Reruns (`--iterate`, then by name with `--timeout 120`) were on main `2a14c6d` (0.1.9), which carries `crates/semanticant-cues/tests/api.rs` (55 tests), and on this branch (57 tests).

## Counts

First run: 74 mutants, 58 caught, 5 missed, 7 unviable, 4 timeouts (58 + 5 + 7 + 4 = 74).
Rerun of the 9 survivors on `2a14c6d`: 3 missed, 2 timeouts, 4 reported unviable. Those 4 were link failures (LNK1104, the test executable still locked), not unviable code: see below.
Rerun by name on this branch (`find.rs:(40:15|96:11)`, `53:40`, `rules.rs:77`, 7 mutants, 120 s limit): 1 caught, 2 missed, 2 timeouts, 2 reported unviable (the same link failure again).

## The 9 survivors of the first run

Baseline and limit: the unmutated baseline passed without hanging (about 1 s test); limit 20 s (auto) in the first run, 120 s in the reruns, where all 4 timeouts still hung.

| Mutant | Verdict | Argument |
|---|---|---|
| find.rs:33:13 (`<` to `<=` in `while p < content.len()`) | equivalent | At `p == content.len()` no cue can match, because `matches_at` needs `at + len <= low.len()` and empty phrases are ignored. The extra pass only does `p += 1` and the loop ends. |
| find.rs:53:40 (`ph.len() - 1` to `ph.len() + 1`, and to `ph.len() / 1`) | equivalent (both missed at 120 s) | The range only gains earlier start positions `q` (`p - len` or earlier). Such a `q` gives `q + len <= p < p + l`, so it never satisfies the covering test `q + ph.len() >= p + l`. |
| find.rs:54:67 (`p + l` to `p * l`) | killed by `a_pseudo_phrase_shorter_than_the_cue_does_not_suppress_it` | Pseudo phrase `no`, cue `no evidence`: the phrase ends before the cue does, so the cue must stay. With the mutated end position the short phrase was taken to cover the cue and suppressed it. Confirmed at 120 s: both variants (`p * l`, `p - l`) fail that test. |
| rules.rs:77:9 (`Display for CueError` returns `Ok(Default::default())`) | killed by `cue_errors_display_names_their_payload` and six tests that read an error message | Confirmed at 120 s: 7 tests fail. |
| find.rs:40:15 (`p += 1` to `p -= 1`) | 1 timeout, counted detected; baseline 1 s, limit 120 s | A loop counter that moves backwards never ends. The baseline test run takes about 1 s and never hangs; the mutant hit the 120 s limit. |
| find.rs:96:11 (`p += l` to `p -= l`) | 1 timeout, counted detected; baseline 1 s, limit 120 s | Same reasoning, same 120 s result. |
| find.rs:40:15 and 96:11 (`+=` to `*=`) | 2 timeouts, counted detected; baseline 1 s, limit 120 s | Timeouts at 20 s in the first run. Two earlier reruns failed to link right after a hung mutant (LNK1104: the executable of the killed test was still locked; I checked that no stale process of mine held the target dir), so cargo-mutants reported them unviable, which says nothing about the tests. Each was then run alone: Build Success, Test Timeout at 120 s. A loop counter that does not advance hangs, and the baseline never hangs, so a timeout counts as detected. |

Test names come from the failing-test lines in the per-mutant logs.

## Unviable

7 mutants did not compile in the first run (`Default::default()` for types without `Default`). They are not counted as caught.

The `*=` and `-=` timeout reruns ran on the `kill-tests` branch, whose tests are those merged as `d632192` (#12, 0.1.10). `git diff 2a14c6d d632192 -- 'crates/*/src'` is empty, so the mutated sources are identical at `2a14c6d`, `0547c2f` and `d632192`.
