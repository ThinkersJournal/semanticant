# README claims: `semanticant-value`

One row per behaviour sentence of `crates/semanticant-value/README.md`, at `origin/main` `f314d5a`.
Tests: `crates/semanticant-value/tests/{value,boundaries,en_packs,readme_claims}.rs`. The root README's unit table and
`convert` rounding claims are already pinned by the first four tests of `readme_claims.rs` (PR #13).

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Turns text into canonical values, driven by packs, never by a hard-coded language | `en_packs.rs::german_calendar_pack_reads_german_dates`, `french_calendar_pack_reads_french_dates`, `german_units_pack_reads_german_quantities`, `spanish_calendar_pack_reads_connector_dates` |
| 2 | `parse_numbers`: digits (sign, group separators, decimals) | `value.rs::digit_numbers`; `boundaries.rs::a_decimal_point_needs_a_digit_after_it` |
| 3 | and spelled-out numbers from a word list (`NumberRules`) | `value.rs::spelled_out_numbers`, `number_word_packs_are_validated`; `boundaries.rs::zero_after_tens_and_a_repeated_scale_do_not_combine`, `a_unit_word_must_be_below_twenty`, `a_scale_word_cannot_repeat_inside_one_number` |
| 4 | Values are `rust_decimal::Decimal` | `readme_claims::number_values_are_decimals` |
| 5 | `parse_quantities`: a number followed by a unit surface from a `UnitTable` | `value.rs::quantities_in_text`, `unit_packs_are_validated`; `en_packs.rs::english_packs_drive_the_parsers` |
| 6 | `convert`: exact decimal factors (and offsets for temperature) | `value.rs::conversions_are_exact`; `readme_claims::convert_is_exact_when_the_result_terminates`, `convert_rounds_a_non_terminating_quotient_at_28_decimal_places` |
| 7 | `parse_dates`: partial dates, never padded | `value.rs::dates`, `textual_dates`, `iso_dates_and_calendar_validity` (a partial reading has `None` fields, asserted by `pd(...)`) |
| 8 | ambiguous `03/04/2026` returns BOTH readings with reasons | `value.rs::ambiguous_numeric_dates_return_every_reading` |
| 9 | calendar validity checked with `jiff` | behaviour: `value.rs::iso_dates_and_calendar_validity`, `an_impossible_date_leaks_no_partial_match`; the dependency is in `Cargo.toml` line 21 (hand-checked) |
| 10 | `parse_times` | `value.rs::times_of_day`; `boundaries.rs::times_read_seconds_and_stop_where_they_end`, `meridiem_must_be_close_to_the_hour` |
| 11 | Every result carries `Reason`s (ids in `RULES.md`) | `boundaries.rs::every_reason_of_a_date_points_at_the_whole_match`, `every_reason_of_a_found_value_points_at_its_span`; `readme_claims::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 12 | Not covered yet: time zones and offsets | `readme_claims::a_time_zone_is_not_part_of_the_time` |
| 13 | Not covered yet: fractions and ranges ("1/2", "3-5") | `value.rs::digit_numbers` ("pages 3-5" gives 3 and 5); `readme_claims::a_range_is_two_numbers_and_a_fraction_is_not_one_value` |
| 14 | Not covered yet: two-digit years | `readme_claims::a_two_digit_year_is_not_read_as_a_year` |
| 15 | Not covered yet: multipliers like "3 million" | `readme_claims::a_digit_number_followed_by_a_scale_word_is_not_multiplied` |
| 16 | Compound units ("km/h") are just a surface form if the pack lists it | `readme_claims::a_compound_unit_is_not_read_unless_the_pack_lists_it` (the English pack lists none, and "5 km/h" yields no quantity at all) |
| 17 | Numbers beyond `Decimal`'s range are skipped, not clamped | `value.rs::digit_numbers` ("beyond Decimal is skipped") |
| 18 | Pack formats `number-words`, `units`, `calendar` (+ optional files) | `value.rs::number_word_packs_are_validated`, `unit_packs_are_validated`, `calendar_packs_are_validated`; `en_packs.rs::connectors_are_off_without_the_pack_row` |
| 19 | Licence: MIT OR Apache-2.0 | hand-checked: workspace `Cargo.toml` |

The six new tests were written from the README sentence, not from the code, and have not been run: the run
record below says which held and which expectation was wrong.

Run record for the 7 new tests (the text above said six; there are seven). `readme_claims.rs`, ticket `bbj2w37m1` (raw 00:29:56Z,
`cb7a7ca`) then `bkxq74xa0` (raw 00:30:37Z, `6fcdf07`, `git status` printed clean, 11 passed with the four older tests).
First run: the compound-unit test was RED on the control because it guessed "5 km/h" is the quantity "5 km"; the real result is that
`parse_quantities("5 km/h")` returns NO quantity (printed: `quantities in "5 km/h": []`), so the test now asserts only that no quantity covers
the whole of "5 km/h". Known-bad run: `RULES.md` `value.quantity` renamed -> RED `every_rule_id_the_crate_emits_is_listed_in_rules_md`.
The six tests that assert documented limits passed on the first run. Ticket `bmeg1pmon` (raw 00:35:37Z, worktree `1bbc87e` clean, `git status`
printed; control GREEN, 11 passed) breaks four of them by making the parser handle the case, each RED by name:
a hyphen after a digit read as a sign (`numbers.rs`, "3-5" -> 3, -5) -> `a_range_is_two_numbers_and_a_fraction_is_not_one_value`;
digit numbers normalised (`r.value.normalize()`, "12.50" -> "12.5") -> `number_values_are_decimals`;
a two-digit year accepted in day/month/year (`dates.rs`) -> `a_two_digit_year_is_not_read_as_a_year`;
a following " UTC" folded into the time span (`dates.rs`) -> `a_time_zone_is_not_part_of_the_time`.
Not broken, with the reason: (1) `a_digit_number_followed_by_a_scale_word_is_not_multiplied`: a multiplier needs a new pass that merges a digit
number with the next scale-word number and builds a combined span and reason; that is tens of lines, not a break. (2)
`a_compound_unit_is_not_read_unless_the_pack_lists_it`: red needs a quantity covering "5 km/h", i.e. a new unit grammar for "/"; and listing "km/h"
in a pack copy changes the pack checksum, so the test would fail for another reason. (3) The fraction half of the range/fraction test ("1/2" not
read as 0.5): only the range half was broken; a fraction parser is also new code. These two tests plus that half stay unproven as detectors. Row 16 now reads: the English pack gives no quantity for "5 km/h".
