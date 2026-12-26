# Mutation record: semanticant-core

cargo-mutants over `semanticant-core`, first run `--no-shuffle -j 1` on main before `tests/api.rs` existed, with the crate's own tests only. The rerun (`--iterate`, missed mutants only) was at main `2a14c6d` (0.1.9), which carries `crates/semanticant-core/tests/api.rs` (72 tests). The survivors of the rerun were then re-tested on this branch with `--timeout 120`.

## Counts

First run: 121 mutants, 91 caught, 16 missed, 14 unviable, 0 timeouts (91 + 16 + 14 = 121).
Rerun on `2a14c6d`: 16 tested, 14 caught, 2 missed.
Confirming run on this branch (4 mutants on `pack.rs:103` and `provenance.rs:49`): 3 caught, 1 missed (`pack.rs:103:9`, equivalent).

## The 16 missed in the first run

| Mutant | Verdict | Killed by |
|---|---|---|
| lang.rs:27:40 (`>` to `>=`, `LangTag::parse`) | killed | `langtag_rejects_nine_char_subtag_but_accepts_eight`, `langtag_canonical_case_per_subtag_kind` |
| lang.rs:35:36 (`&&` to `\|\|`) | killed | `langtag_four_letter_subtag_is_title_case_only_in_first_position`, `langtag_canonical_case_per_subtag_kind` |
| lang.rs:57:9 (`Display for LangTag` returns `Ok(Default::default())`) | killed | `langtag_display_matches_as_str` |
| pack.rs:33:9 (`Sha256Hex::as_str` returns `""` or `"xyzzy"`, two mutants) | killed | `sha256_accepts_exactly_64_lowercase_hex_and_returns_text`, `file_entry_holds_name_and_checksum` |
| provenance.rs:48:20 (match guard `expect_operand` to `true`) | killed | `provenance_malformed_licences_carry_input_text` |
| provenance.rs:49:20 (match guard `!expect_operand` to `true`) | killed by the licence `(MIT OR () Apache-2.0)`, added to the bad-licence list in `provenance_malformed_licences_carry_input_text` | The mutated code accepted the stray `)`: the final check sees depth 0 and no operand pending. The confirming run shows this mutant, and its `false` and `delete !` variants, caught. |
| provenance.rs:51:26 (`<` to `>`) | killed | `provenance_accepts_well_formed_licences` |
| provenance.rs:78:9 (`&&` to `\|\|` in `check_date`) | killed | `provenance_bad_dates_carry_input_text` |
| span.rs:20:9 and 24:9 (`Span::start` and `Span::end` return 0 or 1, four mutants) | killed | `span_accessors_report_bounds_and_length` |
| span.rs:36:35 (`&&` to `\|\|` in `Span::contains`) | killed | `span_contains_includes_equal_and_edge_cases` |
| span.rs:40:20 (`<` to `<=` in `Span::overlaps`) | killed | `span_overlaps_is_half_open` |
| pack.rs:103:9 (`\|\|` to `&&` in `check_file_name`, between `is_empty()` and `starts_with('/')`) | equivalent | An empty name and an absolute name are both still rejected by the segment check that follows (`split('/')`, then `seg.is_empty()`), so the outcome is the same; only the order of the checks differs. |

Test names come from the failing-test lines in the per-mutant logs of the rerun and the confirming run.

## Unviable

14 mutants did not compile (`Default::default()` for types without `Default`). They are not counted as caught.

## Rerun at the current source (2026-12-26)

`cargo mutants -p semanticant-core --no-shuffle -j 1` over the whole crate, own target directory, started 2026-12-26T04:03:21Z on the branch at `f398541` (clean worktree; `git diff f398541 22fb725 -- 'crates/*/src'` is empty, so the mutated source is the same at `22fb725`). `--list` control: 112 mutants. Unmutated baseline 5 s build + 1 s test, limit 20 s (auto).

Result: 112 mutants, 106 caught, 1 missed, 0 timeouts, 5 unviable (106 + 1 + 5 = 112). The one survivor is `pack.rs:103:9` (`||` to `&&` in `check_file_name`), the equivalent mutant already explained above. Since the first run the source changed only by removing `Reason` (moved to `ant-trace`) and adding six lines to `span.rs`, so this run covers the current core after the 0.2.0 change. Later commits that changed source in other crates: `semanticant-value` `dates.rs:266` only (rerun recorded in its file); `-text`, `-pack`, `-cues` and `-lexicon` source is identical to their recorded runs (`git diff 2a14c6d HEAD -- crates/semanticant-<crate>/src` is empty for each).
