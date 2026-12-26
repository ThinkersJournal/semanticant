# README claims: the root `README.md`

One row per behaviour sentence of the repository README, at `origin/main` `f314d5a`. Its code blocks run as
doctests through `crates/semanticant-examples`, but they assert almost nothing (one `assert_eq!` on `fold`); they
only prove the examples compile and run without error. The prose and the code comments that state results are pinned by
`crates/semanticant-examples/tests/readme_claims.rs` (new) and the crate tests named below. "Doctest" below means: compiles and runs, output not asserted.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Status: all six crates published at 0.1.2 on 2026-11-20, tag `v0.1.2`; `semanticant` reserved at 0.0.0 | hand-checked: `git tag -l` lists `v0.1.0` and `v0.1.2`; the crates.io state is external and was not read here. Stale soon: `0.2.0` is on `main` but not published, which the README's own "Unreleased" sentence covers only for entries, not for the status line |
| 2 | Design and decisions in `docs/SPEC-STEP1.md`; changes in `CHANGELOG.md`; packs in `packs/README.md` | `readme_claims::the_files_the_readme_links_to_exist` |
| 3 | The crate table links each crate's README | `readme_claims::the_files_the_readme_links_to_exist` |
| 4 | A `#` line in a code block only lets CI run the example from the repository root | hand-checked: the `set_current_dir` lines are hidden doctest lines (`# `); the doctest passes, so the lines work |
| 5 | Nothing is hard-coded to a language; packs live under `packs/`, not inside the crates | `value/tests/en_packs.rs` (German, French, Spanish packs drive the same parsers); hand-checked: `ls crates/*/packs` finds nothing, `ls packs` finds `de en es fr rust-doc` |
| 6 | For the example sentence the date parser reports 2026-03-03 (with "3rd" part of the date); the number parser reports 21 and also the 2026 inside the date | `readme_claims::the_quickstart_sentence_gives_the_dates_and_numbers_the_readme_names` |
| 7 | Times such as "5 pm" come from `parse_times` | `readme_claims::the_quantities_example_prints_what_its_comment_says` (5pm is 17:00); `value/tests/value.rs::times_of_day` |
| 8 | `parse_quantities` returns `Verdict<Found<Quantity>>`: `q.value.span`, `q.value.value` is `Quantity { value: Decimal, unit: String }`, `unit` is the unit id (`kg`, `cm`, `day`), not the text | `readme_claims::the_quantities_example_prints_what_its_comment_says` ("twelve kilograms" gives unit `kg`) |
| 9 | `convert(&quantity, "m", &units)` converts to another unit id of the same dimension, `Err(ConvertError)` for another dimension, returns `Verdict<Decimal>` | `value/tests/value.rs::conversions_are_exact`; `value/tests/readme_claims.rs::unit_get_and_convert_errors_work_with_question_mark_into_a_boxed_error` |
| 10 | `units.get("cm")` is `Some` for an id and `None` otherwise (id, not surface) | `value/tests/readme_claims.rs::unit_get_and_convert_errors_work_with_question_mark_into_a_boxed_error` |
| 11 | `UnitDef { dimension, factor, offset }`; a base unit has factor 1 and offset 0; `g` has factor 0.001 | `value/tests/readme_claims.rs::the_readme_unit_table_matches_the_pack_exactly` |
| 12 | Build a quantity by hand: `Quantity { value: Decimal::from(5), unit: "kg".to_string() }` | `readme_claims::a_quantity_can_be_built_by_hand_and_converted` |
| 13 | `UnitTable` has no way to list its units | hand-checked: `src/units.rs` public fns are `new`, `with_unit`, `from_pack`, `get` (control: `grep "pub fn" src/units.rs` lists them); an absence |
| 14 | The base ids in `packs/en/units` are `m`, `kg`, `s`, `l`, `F`, `B` | `readme_claims::the_base_unit_ids_are_the_six_the_readme_lists` |
| 15 | `parse_times` finds clock times (`5pm` is 17:00:00) | `readme_claims::the_quantities_example_prints_what_its_comment_says` |
| 16 | A `Reason` has `rule` (a stable id such as `value.quantity`), `span`, `note`; every `Verdict` has `.value` and `.reasons` | `readme_claims::the_quantities_example_prints_what_its_comment_says` (`q.reasons[0].rule`); `core/tests/readme_claims.rs` |
| 17 | `3 March 2027` is found by `parse_dates` | `readme_claims::a_day_first_textual_date_is_found` |
| 18 | `convert` is exact when finite (30 cm is 0.3 m); `1 m` in `ft` is `3.2808398950131233595800524934`, rounded to 28 decimal places | `value/tests/readme_claims.rs::convert_is_exact_when_the_result_terminates`, `convert_rounds_a_non_terminating_quotient_at_28_decimal_places` |
| 19 | `?` works on `ConvertError` and `ValueError` | `value/tests/readme_claims.rs::unit_get_and_convert_errors_work_with_question_mark_into_a_boxed_error` |
| 20 | The unit-id table (id, dimension, factor, offset) | `value/tests/readme_claims.rs::the_readme_unit_table_matches_the_pack_exactly` |
| 21 | Cues: three more crates; a `LangTag` is always required and never defaulted | doctest; `core/tests/readme_claims.rs`; `core/tests/api.rs::langtag_undetermined_constant_is_und_and_parses` |
| 22 | The `en/cues` pack has 11 negation, 5 modality and 7 hedge cues, with the words listed; `cannot` and `certainly` are not found | `readme_claims::the_en_cue_pack_has_the_cues_the_readme_lists` |
| 23 | Cues are matched case-insensitively and come back in text order | `readme_claims::scope_edges_follow_the_readme` ("MAY"); `readme_claims::the_cue_example_finds_not_probably_and_never_with_the_scope_the_comment_shows`; `cues/tests/api.rs::a_cue_phrase_is_lowercased_and_matches_any_case_in_the_text` |
| 24 | Each cue has its own direction and window (`perhaps` 3, `no` 4, `suggests` 5; 3 to 5); most are forward, `ruled out` and `is absent` backward | `readme_claims::cue_windows_and_directions_are_as_the_readme_says` |
| 25 | Punctuation tokens count towards the window; a comma stays inside the scope | `readme_claims::punctuation_counts_towards_the_window_and_a_comma_stays_in_the_scope`; `readme_claims::the_cue_example_finds_not_probably_and_never_with_the_scope_the_comment_shows` ("fine,") |
| 26 | The scope never includes the cue; it stops before a terminator (but, however, although, though, yet, except) or at a sentence-end token, which is left out (`be unwell.` gives `be unwell`); default ends `. ! ? ; 。 ！ ？` | `readme_claims::the_terminators_are_the_six_the_readme_lists`, `readme_claims::scope_edges_follow_the_readme`; `cues/tests/api.rs::the_default_ends_stop_at_exclamation_question_and_semicolon`, `with_ends_replaces_the_default_sentence_ends`; `cues/tests/readme_claims.rs::the_default_sentence_ends_include_the_ideographic_full_stop` |
| 27 | A scope may contain another cue | `cues/tests/api.rs::adjacent_cues_each_get_a_scope_that_may_contain_the_other_cue` |
| 28 | `cue.scope` is `None` for a cue with no direction or an empty scope | `readme_claims::scope_edges_follow_the_readme` (cue right before the end); `cues/tests/api.rs::a_direction_none_cue_has_no_scope_and_only_the_match_reason` |
| 29 | Add rows to `cues.tsv` (format in `crates/semanticant-cues/RULES.md`) to extend it | `cues/tests/api.rs::a_pack_terminator_pseudo_and_ends_files_are_applied`, `cues/tests/readme_claims.rs::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 30 | Sentences: abbreviations come from the caller (no pack ships one), pass them without the trailing dot | `readme_claims::the_sentence_example_splits_after_the_unlisted_period_only`; `text/tests/api.rs::abbreviation_entries_ignore_any_number_of_trailing_dots`; no abbreviation pack: hand-checked, `ls packs/*/` has none (control: the same listing shows `cues`) |
| 31 | `semanticant-text` needs a `LangTag` for segmentation | doctest (the example passes one); `text/tests/api.rs::segmenter_trait_is_usable_generically_and_ignores_language` shows the tag is required in the signature |
| 32 | `fold` returns a `String` with full case folding (`ß` becomes `ss`) and takes no language | `readme_claims::the_sentence_example_splits_after_the_unlisted_period_only`, `readme_claims::fold_keeps_whitespace_and_needs_no_language` |
| 33 | Sentence spans exclude the whitespace between sentences; the folded text keeps it | `readme_claims::the_sentence_example_splits_after_the_unlisted_period_only`, `readme_claims::fold_keeps_whitespace_and_needs_no_language`; `text/tests/api.rs::sentence_spans_exclude_surrounding_whitespace` |
| 34 | Lexicon: `Levenshtein.score(a, b)` (also `JaroWinkler`, `Dice`, `DamerauLevenshtein`) returns `Verdict<f64>`, score in `[0, 1]` with reasons | `lexicon/tests/readme_claims.rs::string_and_token_scores_are_in_unit_range_and_carry_reasons` |
| 35 | A sense inventory is read from a `kind = "lexicon"` pack; no lexicon pack ships in `packs/`; the example builds one with `Pack::from_parts` and `sha256_hex` | `readme_claims::no_pack_under_packs_has_kind_lexicon`; `lexicon/tests/lexicon.rs::inventory_lookup_relations_and_inverses`; doctest |
| 36 | `dog hypernym animal` reads "animal is a hypernym of dog"; the inverse `hyponym` row is added | `lexicon/tests/boundaries.rs::every_relation_has_the_right_inverse` |
| 37 | `SenseId` is opaque; use `lemmas` and `gloss` | `lexicon/README` row 3 in `docs/README-CLAIMS-lexicon.md` (hand-checked, private field) |
| 38 | A pack is a directory with `pack.toml` and the files it lists; `Pack::open` verifies every file's SHA-256 before handing out bytes | `pack/tests/pack.rs::opens_a_good_pack_and_reads_tsv`, `tampered_file_is_refused_naming_both_digests`; `pack/tests/readme_claims.rs` |
| 39 | `manifest()` has name, kind, version, provenance and `files`; `packs/en/number-words` lists `words.tsv` | `pack/tests/api.rs::parse_manifest_reads_every_field_exactly`; `readme_claims::the_number_words_pack_lists_words_tsv` |
| 40 | `file(name)` gives an `Option<&[u8]>` (None for an unlisted name); `text(name)` the same as UTF-8; `tsv(name)` the data rows as `Vec<Vec<&str>>`, skipping `#` and blank lines | `pack/tests/api.rs::open_serves_nested_files_and_reports_unlisted_and_wrongly_cased_names_as_none`, `text_returns_the_exact_utf8_content`, `tsv_of_only_comments_and_blank_lines_is_an_empty_list` |
| 41 | `Pack::from_parts(manifest, files)` needs every listed file; a missing file is an error `listed file is missing: <name>` | `pack/tests/api.rs::from_parts_reports_the_first_missing_file_in_manifest_order`, `pack_error_missing_and_symlink_display` (message read in `pack/src/error.rs:42`) |
| 42 | Next: `crates/semanticant-value/README.md` and `RULES.md` list what is read and the pack formats and ids | `readme_claims::the_files_the_readme_links_to_exist`; `value/tests/readme_claims.rs::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 43 | Part of the field-library layer of the AnalysAnt family; the standing rule (2026-11-18) | hand-checked: a statement of policy attributed to CireSnave, quoted from the portfolio notes, not a behaviour |
| 44 | Licence: MIT OR Apache-2.0 | hand-checked: workspace `Cargo.toml` |
| 45 | Quickstart `Cargo.toml` snippet: `semanticant-value = "0.1"`, `semanticant-pack = "0.1"` | FINDING: true today (crates.io has 0.1.2); it stops matching `main` the moment 0.2.0 is published (the examples run against 0.2.0 path crates). Not changed here: it should change with the publish |

Run record for the 16 new tests (`crates/semanticant-examples/tests/readme_claims.rs`; the commit message of the first version
says 14, there are 16). First ticket `b38odg09f` (raw 00:40:01Z, `1633ba2`) was a dud: the file did not compile (`CueKind` is not `Copy`), so
control and every known-bad read UNVIABLE and proved nothing. Fixed at `c68e61c`. Ticket `bglt8gf15` (raw 00:41:15Z, worktree clean,
`git status` printed): control GREEN (16 passed); each known-bad RED by name:
M1 digit numbers +1 -> `the_quickstart_sentence_gives_the_dates_and_numbers_the_readme_names`;
M2 pm hour not shifted -> `the_quantities_example_prints_what_its_comment_says`;
M3 day-first year +1 -> `a_day_first_textual_date_is_found`;
M4 window +1 -> `punctuation_counts_towards_the_window_and_a_comma_stays_in_the_scope`;
M5 sentence-end ignored -> `scope_edges_follow_the_readme`;
M6 terminators ignored -> `the_cue_example_finds_not_probably_and_never_with_the_scope_the_comment_shows`;
M7 sharp s folds to s -> `the_sentence_example_splits_after_the_unlisted_period_only`;
M8 convert divides by twice the factor -> `a_quantity_can_be_built_by_hand_and_converted` and `the_quantities_example_prints_what_its_comment_says`;
M9 abbreviation merge one byte late -> `the_sentence_example_splits_after_the_unlisted_period_only`;
R1 README without `docs/SPEC-STEP1.md` -> `the_files_the_readme_links_to_exist`;
D1 pack cue `seems` removed -> `the_en_cue_pack_has_the_cues_the_readme_lists`;
D2 `perhaps` window 4 and D3 `is absent` forward -> `cue_windows_and_directions_are_as_the_readme_says`;
D4 terminator `yet` removed -> `the_terminators_are_the_six_the_readme_lists`;
D6 a shipped pack with kind lexicon -> `no_pack_under_packs_has_kind_lexicon`.
Pack-data known-bads rewrite the file and the checksum in `pack.toml`, so the pack still opens; they are restored by `git checkout`.
D5 (litre factor 2 on one surface row) did not turn the base-id test red (another surface row keeps `l` a base unit; it turned
the two conversion tests red instead). Second ticket `b27anuwy7` (raw 00:41:41Z, `c68e61c`, control GREEN 16): D7 a second base unit `pt`
(volume, factor 1) added -> `the_base_unit_ids_are_the_six_the_readme_lists` RED; D8 a second file listed in the number-words pack
-> `the_number_words_pack_lists_words_tsv` RED. All 16 tests are shown red on a known-bad.
Not a test target: rows 1, 4, 13, 37, 43, 44 are hand checks, said in the table.
