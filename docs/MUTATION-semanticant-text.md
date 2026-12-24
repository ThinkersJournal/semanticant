# Mutation record: semanticant-text

cargo-mutants over `semanticant-text` on main before `tests/api.rs` existed, first run `--no-shuffle -j 1` with the crate's own tests only; baseline 3 s build + 0 s test, per-mutant timeout auto-set to 20 s. The rerun (`--iterate`, the missed mutants only) was at main `2a14c6d` (0.1.9), which carries `crates/semanticant-text/tests/api.rs` (42 tests).

## Counts

First run: 61 mutants, 49 caught, 3 missed, 9 unviable, 0 timeouts (49 + 3 + 9 = 61).
Rerun on `2a14c6d`: 3 tested, 3 caught, 0 missed.

## The 3 missed in the first run

| Mutant | Verdict | Killed by |
|---|---|---|
| fold.rs:45:13 (delete match arm `ς` in `fold`) | killed | `fold_full_folding_extras_include_capital_sharp_s_and_capital_sigma` |
| segment.rs:123:25 (`+` to `-` in `sentences`) | killed | `sentence_spans_exclude_surrounding_whitespace` |
| segment.rs:123:35 (`+` to `-` in `sentences`) | killed | `sentence_spans_exclude_surrounding_whitespace` |

Each test name comes from the failing-test lines in the rerun's per-mutant logs. No survivor remains and no equivalence argument is needed.

## Unviable

9 mutants did not compile (`Default::default()` or `Some(Default::default())` for types without `Default`). They test nothing and are not counted as caught.
