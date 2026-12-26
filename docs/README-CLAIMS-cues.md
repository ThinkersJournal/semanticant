# README claims: `semanticant-cues`

One row per behaviour sentence of `crates/semanticant-cues/README.md`, at `origin/main` `3faa851`.
Tests: `crates/semanticant-cues/tests/{api,cues,en_pack,readme_claims}.rs`.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Finds cue phrases for negation, modality and hedging in a token stream (from `semanticant-text`) | `cues.rs::modality_hedge_and_other_kinds_with_strength`, `negation_scope_stops_at_terminator`; `api.rs::cue_kind_values_compare_hash_and_debug` |
| 2 | Reports each cue's scope with the reason the scope ended | `api.rs::a_terminator_closes_the_scope_before_the_window_does`, `a_scope_running_to_the_end_of_the_text_reports_the_text_edge`, `the_scope_reason_carries_the_scope_span`; `cues.rs::window_limits_scope`, `empty_scope_is_reported_not_invented` |
| 3 | Everything language-specific is data in a `kind = "cues"` pack | `api.rs::a_wrong_pack_kind_is_reported_with_the_kind_found`, `a_pack_with_only_cues_tsv_loads_with_default_ends`; `cues.rs::pack_validation` |
| 4 | Cue phrases carry kind, direction (forward/backward/none), window, strength | `api.rs::pack_kind_words_are_trimmed_lowercased_and_unknown_ones_kept_as_other`, `a_direction_none_cue_has_no_scope_and_only_the_match_reason`, `a_zero_window_is_raised_to_one_token`, `strength_is_clamped_to_zero_and_one_and_kept_inside`, `a_found_cue_has_the_documented_fields` |
| 5 | Scope terminators ("but", "however") stop the scope | `cues.rs::negation_scope_stops_at_terminator`; `api.rs::a_pack_terminator_pseudo_and_ends_files_are_applied`, `a_terminator_is_matched_case_insensitively` |
| 6 | Pseudo-cues suppress a cue ("no increase") | `cues.rs::pseudo_cues_suppress_but_stay_visible`, `a_pseudo_phrase_must_cover_the_whole_cue`; `api.rs::a_pseudo_cue_suppresses_but_keeps_the_scope_and_the_reasons_in_order` |
| 7 | Sentence-end tokens stop the scope | `api.rs::the_default_ends_stop_at_exclamation_question_and_semicolon`, `with_ends_replaces_the_default_sentence_ends`; the CJK full stop in the default list: `readme_claims::the_default_sentence_ends_include_the_ideographic_full_stop` |
| 8 | The engine contains no word of any language; the same code reads English, German or Rust doc comments | `cues.rs::the_engine_has_no_language_in_it`; `en_pack.rs::german_and_rust_doc_packs_use_the_same_engine`, `french_cue_pack_scopes_and_suppresses`, `spanish_cue_pack_scopes_and_suppresses` |
| 9 | Scope is a rule window, NegEx-style: from the cue, up to `window` tokens, stopping early at a terminator or sentence end | `readme_claims::the_scope_is_at_most_window_tokens`; `api.rs::a_backward_scope_is_cut_by_the_window`, `a_terminator_closes_the_scope_before_the_window_does` |
| 10 | It is a heuristic, not a parse: "no cough or fever" scopes both (as intended) | `readme_claims::no_cough_or_fever_scopes_both` |
| 11 | "no one came but we did" stops at "but" only if the pack lists it | `readme_claims::but_ends_the_scope_only_when_it_is_a_listed_terminator` |
| 12 | Nothing here has been evaluated against an annotated corpus (BioScope, NegEx test sets) | hand-checked: no corpus file or evaluation test exists in the repo (`git ls-files` over `crates/semanticant-cues` and `packs/`); an absence, not a behaviour |
| 13 | Format and reason ids are in `RULES.md` | `readme_claims::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 14 | Worked, tested example in the root README "Finding cues" (runs as a doctest in CI) | `readme_claims::the_linked_root_readme_section_exists` (heading); that it runs: hand-checked, `semanticant-examples` includes the root README and `cargo test --workspace` runs it |
| 15 | Licence: MIT OR Apache-2.0 | hand-checked: workspace `Cargo.toml` |

Run record for the 6 new tests (`readme_claims.rs`; ticket `bbj2w37m1`, raw 00:29:56Z, worktree `cb7a7ca` clean,
`git status` printed): control GREEN (6 passed). Known-bad each: `RULES.md` `cues.scope.empty` renamed -> RED
`every_rule_id_the_crate_emits_is_listed_in_rules_md`; `rules.rs` `window: window.max(1)` -> `+ 1` -> RED
`the_scope_is_at_most_window_tokens`; root README heading renamed -> RED `the_linked_root_readme_section_exists`.
The three scope-example tests passed on the first run. Second ticket `bpzedusry` (raw 00:31:57Z, worktree `7d649c3` clean, `git status`
printed; control GREEN, 6 passed) gives each a known-bad, each RED by name: terminators ignored (`find.rs` `if false && rules.terminators...`)
-> `but_ends_the_scope_only_when_it_is_a_listed_terminator`; the CJK full stop `\u{3002}` dropped from the default ends (`rules.rs`) ->
`the_default_sentence_ends_include_the_ideographic_full_stop`; the scope also stopping at the word `or` (`find.rs`) -> `no_cough_or_fever_scopes_both`.
