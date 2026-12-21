# Mutation record: semanticant-value

cargo-mutants over `semanticant-value` at main `4bcb9c9` (0.1.6), `--no-shuffle -j 1`, whole crate test suite.
Baseline: 13 s build + 1 s test; cargo-mutants auto-set the per-mutant test timeout to 20 s.

## Counts

| Run | Mutants | Caught | Missed | Unviable | Timeout |
|---|---|---|---|---|---|
| Full | 464 | 348 | 22 | 73 | 21 |
| `--iterate` 1 (boundaries.rs, 7 tests) | 43 re-tested | 14 | 12 | - | 17 |
| `--iterate` 2 (boundaries.rs, 13 tests) | 29 re-tested | 9 | 5 | - | 15 |

Tests added: `crates/semanticant-value/tests/boundaries.rs` (15 tests).

## Still missed after iterate 2

| Mutant | Verdict | Argument |
|---|---|---|
| dates.rs:336:32 `i + 2` to `i * 2` | killed by `a_numeric_date_is_found_after_other_words` (confirmed: caught in a targeted run of 15 mutants on lines 336 and 245, 2026-12-20, all 15 caught) | The guard read the wrong token whenever the date was not at token index 2 or 0; the test puts it at index 4. |
| numbers.rs:245:79 `<` to `<=` | killed by `a_scale_word_cannot_repeat_inside_one_number` (confirmed in the same targeted run) | `one thousand one thousand` must not sum to 2000. |
| numbers.rs:193:21 `i + 1` to `i * 1` in `j.max(i + 1)` | equivalent | `j > i` whenever a value was pushed, so the `max` is a defensive guard that never selects `i + 1`. |
| numbers.rs:303:21 `+` to `-` / `*` in `total.checked_add(current)` | unreachable | Scales are at most u64::MAX and strictly decreasing, so `total + current` cannot overflow a u128; the `else` branch is dead. |

## Timeouts (15 in iterate 2)

A timeout counts as detected only when the baseline never hangs (here 1 s) and the mutant turns a loop counter into a non-advancing or diverging one.

- Loop counter, detected: dates.rs:275, 506, 539, 547 (two), 551; numbers.rs:130, 146, 168, 229, 314 (`k = end + 1` to `end * 1` stalls when `end == k`).
- Constant-return, unconfirmed until a rerun with a longer timeout: dates.rs:225 `gate`, dates.rs:287 `date_at` (two).
- Arithmetic in a trimming loop, unconfirmed: units.rs:239 `-` to `/`.

Unconfirmed means a mutant may be slow rather than hanging; none is counted as killed in the summary above.
