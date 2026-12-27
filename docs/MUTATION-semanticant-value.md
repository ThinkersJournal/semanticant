# Mutation record: semanticant-value

## Run of 2026-12-26 at `00cd0ee` (0.2.0 branch, after the range fixes)

`cargo mutants -p semanticant-value --no-shuffle -j 1`, worktree clean at `00cd0eea3c30ec3a04768f87f677ab1047f1a08b`, own
target directory. Control: `--list` printed 462 mutants (the 12-22 run listed 464; the source changed in
`dates.rs` and `numbers.rs`). Unmutated baseline 14 s build + 1 s test; cargo-mutants set a 20 s limit (20 times the
baseline test time).

### Counts

462 mutants: 367 caught, 4 missed, 73 unviable, 18 timeouts (367 + 4 + 73 + 18 = 462), 48 minutes. The 12-22 run had
464 = 348 / 22 / 73 / 21.

### Timeouts: confirmed hangs

The 22 non-caught, non-unviable mutants (4 missed + 18 timeouts) were rerun with `--iterate --timeout 120`. The
unmutated baseline of that rerun was 19 s build + 2 s test and passed (it never hung), so the 120 s limit is 60 times
the baseline test time. All 18 timeouts hung again at 120 s, so they are hangs and not slow tests, and they count as
detected. The same 4 mutants were missed again. Where they are: loop counters or indexes that stop advancing
(`dates.rs:275`, `506`, `544`, `548`; `numbers.rs:130`, `146`, `168`, `229`, `313`), two constant returns that stop a
scan advancing (`dates.rs:225` `gate`, `dates.rs:287` `date_at` twice) and the trimming loop (`units.rs:239`, `-` to `/`).
A hang is the mutant's effect, not a test result; the rerun states only that each one still did not finish in 120 s.

### The 4 missed: equivalent, reasoned, not proven

No test was written for these: no input that tells the mutant from the original was found, and none is proven not to
exist. Each argument is one reading of the code at `00cd0ee`.

| Mutant | Argument |
|---|---|
| `dates.rs:540:27` `m_idx + 1` to `m_idx * 1` (`i = m_idx + 1` after a 12-hour time with an hour outside 1-12) | The scan then restarts on the marker token; a marker is alphabetic and a time starts on a digit, so rescanning it finds nothing. |
| `numbers.rs:193:21` `i + 1` to `i * 1` in `j.max(i + 1)` | `j >= i + 1` whenever this line runs: the loop above it consumed the digit at `i` (guarded by `is_digit(cs[i].1)`), so `max` never picks `i + 1`. |
| `numbers.rs:303:21` `end + 1` to `end - 1` and to `end * 1` (`k = end + 1` when `total + current` overflows) | The overflow branch is not reached: units are `u32`, a scale of 100 needs `current < 100`, other scales are `u64` and strictly descending, so `total + current` stays far below `u128::MAX`. |

The 12-22 record gave the same verdicts for `numbers.rs:193` and `303`; `dates.rs:540` is new, from the line shift of the
`parse_times` range fix.


cargo-mutants over `semanticant-value` at main `4bcb9c9` (0.1.6), `--no-shuffle -j 1`, whole crate test suite.
Baseline: 13 s build + 1 s test; cargo-mutants auto-set the per-mutant test timeout to 20 s.

## Earlier run: 2026-12-20 to 12-22 at `4bcb9c9` (0.1.6)

### Counts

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

Baseline 1 s test; cargo-mutants auto-set a 20 s limit. All 19 timeouts of the 2026-12-20 rerun were repeated at `--timeout 120` (45 mutants matched the filter: 10 caught, 16 unviable, 19 timeouts). Every one still hung at 120 s, 120 times the baseline, so they are hangs and not slow tests; all 19 count as detected.

- Loop counter or non-advancing index: dates.rs:275 (`+=` to `-=`, `*=`), 506, 539, 547, 551; numbers.rs:130, 146, 168, 229, 314 (`+` to `-` and `*`: `k = end + 1` stalls when `end == k`).
- Constant return that stops the scan advancing: dates.rs:225 `gate` and dates.rs:287 `date_at` (two) with `Some((0, vec![]))` or `Some((1, vec![]))`.
- Trimming loop: units.rs:239 `-` to `/`.
