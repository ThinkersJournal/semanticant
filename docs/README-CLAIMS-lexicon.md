# README claims: `semanticant-lexicon`

One row per behaviour sentence of `crates/semanticant-lexicon/README.md`, at `origin/main` `f314d5a`.
Tests: `crates/semanticant-lexicon/tests/{lexicon,boundaries,readme_claims}.rs`.
Finding: `RULES.md` omitted three reason ids the crate emits (`lexicon.string.damerau_levenshtein`,
`lexicon.taxonomy.leacock_chodorow`, `lexicon.taxonomy.jiang_conrath`); `readme_claims::every_rule_id_the_crate_emits_is_listed_in_rules_md`
is meant to pin it. The omission was found by a `grep` of `src/` against `RULES.md` (read, not run as a test); this branch adds the three ids to `RULES.md`, and the run record must show the test red on the unfixed `RULES.md` before it counts.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | `SenseInventory` is the interface to any sense inventory (lemmas -> senses, typed relations, glosses) | `lexicon.rs::inventory_lookup_relations_and_inverses`; `boundaries.rs::every_relation_has_the_right_inverse` |
| 2 | `InMemoryInventory` loads one from a pack (`kind = "lexicon"`, `senses.tsv`, `relations.tsv`) | `lexicon.rs::inventory_lookup_relations_and_inverses`, `inventory_refuses_bad_packs`; `boundaries.rs::inventory_errors_say_what_is_wrong` |
| 3 | `SenseId` is opaque and local to an inventory | hand-checked: `src/inventory.rs:8` `pub struct SenseId(pub(crate) u32)`: the field is not public, so an outside crate cannot build one; no test can show a compile error here |
| 4 | Global identity is not this crate's job | hand-checked: no id type besides `SenseId` and no registry lookup in `src/`; an absence |
| 5 | `Measure<T>`: `score(a, b) -> Verdict<f64>` | `lexicon.rs::measures_are_usable_as_trait_objects`, `string_measures_known_values` |
| 6 | Strings: Levenshtein, Damerau-Levenshtein, Jaro-Winkler, Dice bigrams | `lexicon.rs::string_measures_known_values`, `damerau_levenshtein_counts_a_swap_as_one_edit`, `jaro_winkler_gives_no_prefix_boost_below_jaro_0_7`; `boundaries.rs::levenshtein_counts_deletions_down_to_a_short_string`, `jaro_finds_a_match_exactly_one_window_ahead`, `jaro_counts_transpositions_against_the_right_letters`, `dice_names_the_short_string_rule_when_either_side_is_short` |
| 7 | Token sets: Jaccard, overlap, containment | `lexicon.rs::token_set_measures` |
| 8 | Taxonomies: path, Wu-Palmer, Leacock-Chodorow, Resnik, Lin, Jiang-Conrath with intrinsic information content | `lexicon.rs::taxonomy_path_and_wu_palmer`, `taxonomy_information_content`, `jiang_conrath_distance_and_similarity`, `leacock_chodorow_normalised`, `zero_information_senses`, `equally_informative_ancestors_resolve_deterministically`, `cyclic_hypernyms_terminate`; `boundaries.rs::the_common_ancestor_with_the_shorter_total_distance_wins_a_depth_tie` |
| 9 | Vectors from a caller-supplied `Embedder` (cosine) | `lexicon.rs::cosine_over_a_caller_supplied_embedder` |
| 10 | No model ships here | hand-checked: `Cargo.toml` has no data or model dependency and `src/` reads no file; an absence |
| 11 | Scores are in `[0, 1]` (Resnik scores the IC itself, unscaled, also in `[0, 1]` with intrinsic IC) and carry reasons | strings and token sets: `readme_claims::string_and_token_scores_are_in_unit_range_and_carry_reasons`; taxonomy: `lexicon.rs::wu_palmer_stays_in_range_across_unequal_depths` and the other taxonomy tests; Resnik: `taxonomy_information_content`; cosine of a non-finite vector: `cosine_of_a_non_finite_vector_scores_zero` |
| 12 | Standard library plus `semanticant-core` and `semanticant-pack` | `readme_claims::the_crate_depends_on_exactly_core_and_pack` |
| 13 | Pack format and reason ids are in `RULES.md` | `readme_claims::every_rule_id_the_crate_emits_is_listed_in_rules_md` |
| 14 | Worked, tested example in the root README "Comparing strings and looking up senses" (runs as a doctest in CI) | `readme_claims::the_linked_root_readme_section_exists` (heading); that it runs: hand-checked, `semanticant-examples` includes the root README and `cargo test --workspace` runs it |
| 15 | Licence: MIT OR Apache-2.0 | hand-checked: workspace `Cargo.toml` |

Run record for the 4 new tests (`readme_claims.rs`; ticket `bbj2w37m1`, raw 00:29:56Z, worktree `cb7a7ca` clean,
`git status` printed): control GREEN (4 passed). Known-bad each: the unfixed `RULES.md` (without
`lexicon.string.damerau_levenshtein`) -> RED `every_rule_id_the_crate_emits_is_listed_in_rules_md` ("lexicon.string.damerau_levenshtein
is emitted but not in RULES.md"), which settles the finding above; an extra `sha2` dependency -> RED
`the_crate_depends_on_exactly_core_and_pack`; root README heading renamed -> RED `the_linked_root_readme_section_exists`.
`string_and_token_scores_are_in_unit_range_and_carry_reasons` passed on the first run. Second ticket `bpzedusry` (raw 00:31:57Z, worktree
`7d649c3` clean; control GREEN, 4 passed): Levenshtein written as `2.0 - d/max` -> RED, "levenshtein(\"kitten\",\"sitting\") = 1.5714285714285714".
