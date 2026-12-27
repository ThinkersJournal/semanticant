# Mutation record: semanticant-lexicon

## Run of 2026-12-26 at `00cd0ee` (0.2.0 branch, after the range fixes)

`cargo mutants -p semanticant-lexicon --no-shuffle -j 1`, worktree clean at `00cd0eea3c30ec3a04768f87f677ab1047f1a08b`, own
target directory. Unmutated baseline 32 s build + 3 s test; cargo-mutants set a 20 s limit.

### Counts

457 mutants: 329 caught, 2 missed, 124 unviable, 2 timeouts (329 + 2 + 124 + 2 = 457).

### Timeouts

The 2 timeouts of the first run, both in `strings.rs` (`66:37` is line 66, column 37): `66:37` (`-` to `+` in
`DamerauLevenshtein::distance`, 11 s build, hit the 20 s limit) and `128:19` (`+=` to `*=` in `jaro`, 3 s build, hit the
20 s limit). The first run's unmutated baseline was timed once: 32 s build + 3 s test.

The 4 non-caught, non-unviable mutants (2 missed + 2 timeouts) were rerun with `--iterate --timeout 120`. That
command's own unmutated baseline was timed once as well: 24.6 s build + 1.2 s test, passed, so the 120 s limit is
about 100 times the baseline test time (the "1 s" is the test alone; a hang is the mutant's loop, not the test). Result:
2 missed, 1 caught, 1 timeout.

- `strings.rs:66:37`: caught. In the rerun the test run failed in 1.0 s (exit 101), a real test failure. The first run's timeout at 20 s was therefore not a hang: the mutant was never run to completion that time (cause not measured; the run shared the machine with other builds). Counted as caught from the rerun, not from the first run.
- `strings.rs:128:19`: timed out again, at 120.06 s against a 1.2 s baseline test. A hang, counted as detected (the hang is the mutant's effect, not a test result).

Tally of the 2 first-run timeouts: 1 undetermined in the first run (`66:37`, cause not measured) and then caught by the rerun; 1 detected as a hang (`128:19`, 120.06 s against a 1.2 s baseline test).

### The 2 missed: equivalent, reasoned, not proven

- `strings.rs:103:21`, `||` to `&&` in `jaro`: both-empty input already returned 1.0 at line 100. With `&&`, one empty input skips the guard, the match loops find nothing, and `matches == 0` (about line 121) returns 0.0, the value the guard returned. No input observes it. Reasoned from the source; no test shows it.
- `taxonomy.rs:75:86`, `<` to `<=` in `common` (`s.0 < bs.0`): the candidates come from the keys of the ancestor map of one sense, so each `s` is a distinct id and never equals the best one's id; `<` and `<=` give the same answer on every input. Reasoned, not proven. The neighbouring mutants of that tie-break are killed by `a_full_tie_between_common_ancestors_names_the_lower_id` in `tests/boundaries.rs`: with `total < *bt` changed to `<=` the test fails, and it passes unmutated. With the `s.0 <= bs.0` mutant itself the test passes (run 2026-12-27), which is the equivalence above seen from the test side.

## Earlier run (0.1.7)

cargo-mutants over `semanticant-lexicon` at main `3f7b336` (0.1.7), `--no-shuffle -j 1`, whole crate test suite.
Baseline: 12 s build + 1 s test; cargo-mutants auto-set the per-mutant test timeout to 20 s.

## Counts

442 mutants: 311 caught, 13 missed, 117 unviable, 1 timeout (311 + 13 + 117 + 1 = 442).

Tests added: `crates/semanticant-lexicon/tests/boundaries.rs` (7 tests). A rerun of the missed mutants by name follows below once it has returned.

## The 13 missed

| Mutant | Verdict | Argument |
|---|---|---|
| inventory.rs:49, 50, 51, 52 (arms `Hyponym`, `Meronym`, `Holonym`, `Synonym` of `Relation::inverse`) | killed by `every_relation_has_the_right_inverse` | Without the arm the `_ => None` fallback returned `None`; the test asserts each inverse. |
| inventory.rs:92 (`Display for InventoryError` returns `Ok(Default::default())`) | killed by `inventory_errors_say_what_is_wrong` | The messages were never read; the test checks each names its payload. |
| strings.rs:22:37 (`prev[j + 1] + 1` to `prev[j * 1] + 1` in `Levenshtein::distance`, the deletion cell) | killed by `levenshtein_counts_deletions_down_to_a_short_string` (`abc` vs `ac`, `sitting` vs `kitten`) | The mutant reads the diagonal cell instead of the cell above, so a deletion in the middle of a string is never found: `abc` vs `ac` scored 2 instead of 1. Two earlier versions of this test did not kill it (`abc` vs `x`, then `ab` vs `cb`), because I first misread the mutant as the `+` on line 21; the confirming run at 120 s still showed it missed. The new assertions were checked by applying the mutant by hand (the test failed), and then by a single cargo-mutants rerun: 2 of 2 mutants caught, cargo-mutants confirmed. |
| strings.rs:111 (two mutants, `i + window + 1` in `jaro`) | killed by `jaro_finds_a_match_exactly_one_window_ahead` | A match exactly one window ahead was lost, so `bcda` vs `abcd` scored 0. |
| strings.rs:128 (`k += 1` to `k *= 1`) | see timeout below; also killed by `jaro_counts_transpositions_against_the_right_letters` | `k` stuck compares every later match with the first letter. |
| strings.rs:173 (`||` to `&&` in `Dice::score`) | killed by `dice_names_the_short_string_rule_when_either_side_is_short` | The reason note that names the equality rule is only produced on the short-string path. |
| taxonomy.rs:67 (`da + db` to `da * db`) and 69:52 (`<` to `>`) | killed by `the_common_ancestor_with_the_shorter_total_distance_wins_a_depth_tie` | Two ancestors at the same depth: total 4 against 5 by sum, 4 against 4 by product; the test expects the one with the shorter sum. |
| strings.rs:103 (`||` to `&&` in `jaro`, `a.is_empty() \|\| b.is_empty()`) | equivalent | With one side empty the match loop has an empty range, so `matches == 0` returns `0.0`, the same value. |
| taxonomy.rs:69:82 (`s.0 < bs.0` to `<=`) | equivalent | `s` and `bs` are different map keys, so their ids are never equal; `<` and `<=` pick the same ancestor. |

## The timeout

strings.rs:128 `k += 1` to `k *= 1` in `jaro`: counted as detected only for the hang (a stuck index in `while !bm[k]`), limit 20 s against a 1 s baseline. 1 timeout, counted detected; baseline 1 s, limit 20 s in the first run and 120 s in the rerun, where it still hung.

## Rerun by name (120 s limit)

34 mutants on the 13 lines plus the timeout line: 30 caught, 3 missed, 1 timeout. Missed: strings.rs:103:21 and taxonomy.rs:69:82 (both equivalent, see above) and strings.rs:22:37, for which the test above was then added. A confirming run of `strings.rs:(22:37|128):` at 120 s kept strings.rs:22:37 missed (the first two test versions, see the table); the third version fails under a hand-applied copy of the mutant and kills both mutants of strings.rs:22:37 in a single cargo-mutants rerun (2 of 2 caught). The timeout, strings.rs:128:19, still hangs at 120 s with a 1 s baseline, so it counts as detected.

The single reruns of `strings.rs:22:37` and `strings.rs:128` ran on the `kill-tests` branch, whose tests are those merged as `d632192` (#12, 0.1.10). `git diff 2a14c6d d632192 -- 'crates/*/src'` is empty, so the mutated sources are identical at `2a14c6d`, `0547c2f` and `d632192`.
