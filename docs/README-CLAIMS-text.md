# README claims: `semanticant-text`

One row per behaviour sentence of `crates/semanticant-text/README.md`, at `origin/main` `3faa851`.
Tests: `crates/semanticant-text/tests/{api,text,readme_claims}.rs`.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Unicode normalisation with an offset map back to the original | `api.rs::normalise_each_form_on_compatibility_characters`, `normalise_nfc_composes_and_nfkd_decomposes_with_offsets`, `original_span_maps_through_a_decomposition_in_the_middle`, `original_span_treats_crlf_as_one_cluster`, `original_span_rejects_empty_and_out_of_range_spans`; `text.rs::normalise_forms_and_offsets`, `normalise_matches_whole_string_on_ordinary_text` |
| 2 | Case folding | `api.rs::fold_*` (15 tests); `text.rs::fold_default_and_overrides` |
| 3 | Word tokenisation | `api.rs::token_kinds_are_pinned_per_class`, `whitespace_tokens_include_tabs_newlines_and_ideographic_space`; `text.rs::tokens_cover_text_exactly_with_kinds` |
| 4 | Sentence segmentation | `api.rs::sentence_*` (3 tests); `text.rs::sentences_pure_uax29_breaks_after_abbreviation` |
| 5 | Every span is a byte range into the ORIGINAL text | `api.rs::token_spans_are_byte_offsets_into_the_original`, `sentence_spans_are_byte_offsets_with_multibyte_text`; `text.rs::tokens_cover_text_exactly_with_kinds` |
| 6 | No language is hard-coded: language behaviour is data the caller passes in | `api.rs::tokens_ignore_the_language_tag`, `segmenter_trait_is_usable_generically_and_ignores_language`, `empty_abbreviation_set_changes_nothing`, `fold_override_replacement_is_not_lowercased_and_beats_the_default_fold`; `text.rs::sentences_pure_uax29_breaks_after_abbreviation` (no data, no merge) vs `sentences_abbreviation_data_merges_and_explains` (data, merge) |
| 7 | Turkic case rules are passed in as data | `api.rs::fold_dotted_capital_i_lowercases_to_i_plus_combining_dot_without_override`, `fold_override_matches_the_source_char_not_its_lowercase`; `text.rs::fold_default_and_overrides` |
| 8 | Tokenisation and sentence boundaries follow UAX #29 via `unicode-segmentation` | behaviour: `text.rs::tokens_keep_contractions_and_decimals_per_uax29`, `api.rs::sentence_without_terminal_punctuation_is_one_span_with_uax29_reason`; dependency: `readme_claims::unicode_segmentation_is_a_dependency` |
| 9 | Abbreviation handling is a data-driven merge pass that records a `Reason` | `api.rs::abbreviation_merge_reason_is_exact`, `abbreviation_merge_only_affects_the_abbreviation_sentence`, `abbreviation_set_equality_is_case_and_dot_insensitive`; `text.rs::sentences_abbreviation_data_merges_and_explains`, `abbreviation_matching_is_case_insensitive_and_whole_word`, `only_a_dot_marks_an_abbreviation` |
| 10 | The `Segmenter` trait lets another segmenter be dropped in | `api.rs::segmenter_trait_is_usable_generically_and_ignores_language`; `text.rs::segmenter_is_object_safe`. "ICU-based, for CJK/Thai" is an example, not a claim: no ICU segmenter is shipped or tested |
| 11 | Rule ids are in `RULES.md` | `readme_claims::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 12 | Worked, tested example in the root README "Splitting sentences and folding case" (runs as a doctest in CI) | `readme_claims::the_linked_root_readme_section_exists` (heading); that it runs: hand-checked, `crates/semanticant-examples/src/lib.rs` includes the root README and `cargo test --workspace` runs it |
| 13 | Licence: MIT OR Apache-2.0 | hand-checked: workspace `Cargo.toml`; not a behaviour |

Run record for the 3 new tests (`readme_claims.rs`; ticket `bbj2w37m1`, raw 00:29:56Z, worktree `cb7a7ca` clean,
`git status` printed): control GREEN (3 passed). Known-bad each: `RULES.md` row `text.sentence.uax29` renamed -> RED
`every_rule_id_the_crate_emits_is_listed_in_rules_md` ("text.sentence.uax29 is emitted but not in RULES.md");
root README heading renamed -> RED `the_linked_root_readme_section_exists`. `unicode_segmentation_is_a_dependency` first had
no known-bad run (removing the dependency stops the crate compiling, which is not a red test). Ticket `bmeg1pmon` (raw 00:35:37Z, worktree
`1bbc87e` clean, `git status` printed; control GREEN, 3 passed) quotes the key in `Cargo.toml` (`"unicode-segmentation" = "1.13.3"`, valid TOML, the crate
still builds) -> RED `unicode_segmentation_is_a_dependency`.
