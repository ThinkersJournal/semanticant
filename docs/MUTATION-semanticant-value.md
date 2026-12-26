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

## Timeouts

Baseline and limit: the unmutated baseline passed without hanging (1 s test); limit 20 s (auto) in the full run, 120 s in the repeat. 19 of the 21 timeouts in the full run's count are shown below as repeated at 120 s; this record does not show a 120 s repeat for the other 2.

Baseline 1 s test; cargo-mutants auto-set a 20 s limit. All 19 timeouts of the 2026-12-20 rerun were repeated at `--timeout 120` (45 mutants matched the filter: 10 caught, 16 unviable, 19 timeouts). Every one still hung at 120 s, 120 times the baseline, so they are hangs and not slow tests; all 19 count as detected.

- Loop counter or non-advancing index: dates.rs:275 (`+=` to `-=`, `*=`), 506, 539, 547, 551; numbers.rs:130, 146, 168, 229, 314 (`+` to `-` and `*`: `k = end + 1` stalls when `end == k`).
- Constant return that stops the scan advancing: dates.rs:225 `gate` and dates.rs:287 `date_at` (two) with `Some((0, vec![]))` or `Some((1, vec![]))`.
- Trimming loop: units.rs:239 `-` to `/`.

## Addendum: dates.rs:266 (2026-12-26)

`dates.rs:266` is the only source line of this crate changed after `2a14c6d` (`Some(span)` to `Some(span.into())`). At `fe66947`, `cargo mutants -p semanticant-value -F 'dates\.rs:266:' --no-shuffle -j 1` (`--list` control: 1 mutant, `delete field span`): 1 caught, 0 missed, 0 unviable, 0 timeouts. Unmutated baseline 12 s build + 1 s test, limit 20 s (auto). The other mutants of `dates.rs` were not rerun.
