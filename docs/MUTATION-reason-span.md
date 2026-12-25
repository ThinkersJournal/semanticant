# Mutation record: the `Reason::span` change (0.2.0)

Two kinds of evidence, both at the 0.2.0 branch. Source files are identical at `254d64d`,
`51edcd8` and `dafb37c` (later commits changed tests and docs only).

## cargo-mutants on the changed source (`--in-diff`)

Run SHA `51edcd8` (worktree clean, printed). Diff = `git diff origin/main` over
`crates/semanticant-core/src` and `crates/semanticant-value/src` (137 lines). Command:
`cargo mutants --in-diff <diff> --no-shuffle -j 1`, own target dir. Control: `--list` printed 4
mutants (an earlier attempt with a pathspec that matched nothing printed "Diff file is empty" and
listed 0, so the control does separate a working from a broken diff).

| listed | caught | missed | unviable | timeouts | total |
|--------|--------|--------|----------|----------|-------|
| 4 | 2 | 0 | 2 | 0 | 4 |

- caught: `dates.rs:250` `parse_dates -> vec![]`; `dates.rs:266` delete field `span` from the `Reason` expression.
- unviable (do not compile): `span.rs:12` `From<Span> for ByteRange::from -> Default::default()` (`ByteRange` has no `Default`); `dates.rs:250` `parse_dates -> vec![Default::default()]` (`DateMatch` has no `Default`).
- Baseline: 15 s build, 1 s test. No LNK1104 (no mutant hung; no timeout outcome).
- The changed lines in `lib.rs` (re-exports) and the deleted `reason.rs` produce no mutants.

## Hand breaks of every place a `Reason` gets a span (11)

Run SHA `254d64d`, clean worktree (printed), own target dir. Each break empties (or removes) one reason's span;
the crate's own tests are the detector. Control green first (cues 77, text 53, value 39 passed).

| break | where | result |
|-------|-------|--------|
| B1 | cues `cues.cue.match` | RED `the_scope_reason_carries_the_scope_span` |
| B2 | cues `cues.cue.suppressed_pseudo` | RED (3 tests) |
| B3 | cues scope reason | RED `the_scope_reason_carries_the_scope_span` |
| B4 | text abbreviation reason | RED (3 tests) |
| B5 | value partial-date reason | survived (reasoned equivalent: `parse_dates` overwrites every reading reason's span, see B6; not proven) |
| B6 | value date reasons set to `None` | RED `every_reason_of_a_date_points_at_the_whole_match` |
| B7 | value date-ambiguous reason | survived (reasoned equivalent, as B5) |
| B8 | value time reason | survived at `254d64d`; RED with the new test |
| B9 | value `number.digits` | survived at `254d64d`; RED with the new test |
| B10 | value `number.words` | survived at `254d64d`; RED with the new test |
| B11 | value `quantity` | survived at `254d64d`; RED with the new test |

Totals: 11 breaks; 5 red at `254d64d` (B1-B4, B6), 6 survived; the new test
`boundaries.rs::every_reason_of_a_found_value_points_at_its_span` turns B8-B11 red by name (control green,
16 passed), leaving B5 and B7 as the two reasoned-equivalent survivors.
