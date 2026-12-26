# README claims: the "at a glance" sentences

Scope: claims in the six crate READMEs not covered by the other `README-CLAIMS*.md`. README ref `80b8854`. Some claims are not listed here.
Method: source at `80b8854` and tests read; nothing run. `file::test` is in that crate's `tests/`. File names in hand checks are in that crate's `src/` unless named; `ant-trace` is 0.1.1.

Totals: **203 claims**: test 109, hand check 89, UNTESTED 4, contradicted 1.

## Contradicted by the source

- X1 pack (reworded in the README at `readme-gaps-part1`), "`Field`: a required key is missing or has the wrong type": also returned for a mistyped optional key (`manifest.rs:9`; `api::parse_manifest_rejects_a_mistyped_optional_provenance_key`).

Incomplete, not counted: `YYYY-M[-D]` also takes `/` and `.`; "`pack.tsv` strips `\r`" only where it ends a line.


## core

- C1 no features; re-exports; manifest in pack; edition, MSRV, std: hand check: lib.rs:20, Cargo.toml
- C2 derives, fields, signatures of this crate's types: hand check: span.rs, error.rs, lang.rs, pack.rs, provenance.rs
- C3 Reason, ByteRange, Verdict shapes and derives: hand check: ant-trace reason.rs:10, range.rs:10
- C4 new has no reasons; map keeps, and_then appends: api::verdict_new_has_no_reasons, verdict_map_changes_value_and_keeps_reasons, verdict_and_then_uses_value_and_accumulates_reasons_in_order
- C5 Span orders by start then end: api::span_derives_copy_ord_and_hash
- C6 ByteRange orders likewise: hand check: ant-trace range.rs:10
- C7 EmptyField names; blank counts: hand check: pack.rs:81, provenance.rs:21
- C8 reversed ByteRange gives InvalidRange, not re-exported; no From<ByteRange> for Span: hand check: ant-trace range.rs:39, lib.rs:20
- C9 LangTag refusal keeps input; FromStr error: api::langtag_from_str_error_matches_parse
- C10 Display = as_str: api::langtag_display_matches_as_str
- C11 adjacent spans do not overlap: api::span_overlaps_is_half_open
- C12 empty span strictly inside overlaps: hand check: span.rs:45
- C13 union covers a gap: hand check: span.rs:49
- C14 contains is inclusive: api::span_contains_includes_equal_and_edge_cases
- C15 uppercase checksum refused: api::sha256_rejects_uppercase_with_input_in_error
- C16 no hashing, TOML or serde: hand check: Cargo.toml:18
- C17 date shape and ranges; 02-31 passes: api::provenance_bad_dates_carry_input_text, provenance_accepts_calendar_shaped_dates_at_edges
- C18 licence grammar: api::provenance_malformed_licences_carry_input_text
- C19 duplicate names case-sensitive: hand check: pack.rs:89
- C20 version only non-empty: hand check: pack.rs:81
- C21 LangTag subtag and case rules; und: api::langtag_canonical_case_per_subtag_kind, langtag_rejects_nine_char_subtag_but_accepts_eight
- C22 order: schema, names, provenance, files: api::manifest_schema_is_checked_before_empty_fields, manifest_empty_fields_are_checked_before_provenance, manifest_provenance_error_is_reported_before_empty_files
- C23 order inside provenance and file list: hand check: provenance.rs:21, pack.rs:89
- C24 refused file names: api::manifest_bad_file_names_are_refused_with_the_name
- C25 no rule ids defined or checked: hand check: lib.rs
- C26 add the crate at "0.2" (likewise all six): UNTESTED: crates.io not read

## text

- T1 crate root, no features, core not re-exported: hand check: lib.rs, Cargo.toml
- T2 segmenter, token, normalise signatures: hand check: segment.rs:33, normalise.rs
- T3 derives, Send + Sync, none non_exhaustive: hand check: segment.rs, normalise.rs
- T4 core types as described: hand check: core/src, ant-trace
- T5 lang ignored: api::tokens_ignore_the_language_tag
- T6 sentences trimmed: api::sentence_spans_exclude_surrounding_whitespace
- T7 blank segments dropped: api::tokens_and_sentences_of_empty_or_blank_text_are_empty_or_whitespace_only
- T8 tokens cover input in order: text::tokens_cover_text_exactly_with_kinds
- T9 merge only with abbreviations: text::sentences_abbreviation_data_merges_and_explains, sentences_pure_uax29_breaks_after_abbreviation
- T10 whole run before the dot: text::abbreviation_matching_is_case_insensitive_and_whole_word
- T11 multi-word entry or "(Dr." never matches: hand check: segment.rs:158
- T12 token kind rules: api::token_kinds_are_pinned_per_class
- T13 unmerged: one uax29 reason, no span: api::sentence_without_terminal_punctuation_is_one_span_with_uax29_reason
- T14 one reason per removed break: text::sentences_abbreviation_data_merges_and_explains
- T15 merges across blank lines: hand check: segment.rs:113
- T16 no errors or panics: UNTESTED: universal absence
- T17 empty text, empty results: api::tokens_and_sentences_of_empty_or_blank_text_are_empty_or_whitespace_only
- T18 Token.text is the input slice: text::tokens_cover_text_exactly_with_kinds
- T19 original_span None when empty or out of range: api::original_span_rejects_empty_and_out_of_range_spans
- T20 otherwise union of clusters: text::normalise_forms_and_offsets
- T21 entries: any case, trailing dots ignored: api::abbreviation_set_equality_is_case_and_dot_insensitive
- T22 interior dot kept: text::sentences_abbreviation_data_merges_and_explains
- T23 empty entries dropped: api::abbreviation_set_drops_blank_and_dot_only_entries
- T24 to_lowercase, no Turkic rules: hand check: segment.rs:64
- T25 Segmenter object-safe, no Send bound: text::segmenter_is_object_safe

## pack

- P1 root, no features, signatures: hand check: lib.rs, pack.rs:25, manifest.rs:20
- P2 derives, payload types, no From<io::Error>: hand check: error.rs
- P3 open: all or nothing: pack::tampered_file_is_refused_naming_both_digests
- P4 tsv skips blank and # lines; header kept: hand check: pack.rs:96
- P5 sha256_hex of raw bytes: api::sha256_hex_matches_published_vectors
- P6 lang, url, retrieved optional: api::parse_manifest_without_lang_url_or_retrieved_gives_none
- P7 file() case-exact; subdirectories: api::open_serves_nested_files_and_reports_unlisted_and_wrongly_cased_names_as_none
- P8 open follows filesystem case rules: hand check: pack.rs:34
- P9 missing pack.toml is Io: api::open_refuses_a_directory_without_a_manifest_naming_the_path
- P10 bad names and uppercase checksum: Invalid: hand check: manifest.rs:42
- P11 absent listed file: Missing: api::open_reports_a_listed_file_in_a_missing_subdirectory_as_missing
- P12 payloads: listed name, bare key: api::from_parts_names_the_second_file_when_only_it_is_corrupt, parse_manifest_names_each_missing_provenance_key
- P13 CoreError converts to Invalid: api::pack_error_from_core_error_wraps_as_invalid
- P14 source() only for Io, Invalid: api::pack_error_io_display_and_source, pack_error_invalid_display_and_source_is_the_core_error
- P15 schema outside u32: Field; other: Invalid: api::parse_manifest_rejects_a_schema_outside_u32_as_a_schema_field_error, parse_manifest_rejects_schema_zero_and_two_as_unsupported
- P16 blank, bad lang, duplicate, no files: Invalid: api::parse_manifest_rejects_blank_name_version_and_kind, parse_manifest_rejects_a_bad_language_tag, parse_manifest_rejects_duplicate_file_names, parse_manifest_rejects_an_empty_files_list_as_an_empty_field
- P17 missing provenance or files: Field: hand check: manifest.rs:32
- P18 relative dir; not a pack.toml path; synchronous: hand check: pack.rs:25
- P19 listed directory is Io: api::open_reports_a_listed_directory_as_an_io_error_naming_it
- P20 unreadable listed file is Io: UNTESTED: needs a permission-denied file
- P21 non-UTF-8 pack.toml is Io: hand check: pack.rs:27
- P22 nonexistent dir is Io: api::open_refuses_a_directory_that_does_not_exist
- P23 files keep manifest order: api::parse_manifest_keeps_file_order
- P24 unknown keys ignored: api::parse_manifest_ignores_unknown_keys
- P25 no semver check or licence lookup: hand check: core/src/provenance.rs:21
- P26 file() None only for unlisted name: hand check: pack.rs:53
- P27 tsv keeps empty cells: api::tsv_keeps_empty_fields_between_and_after_tabs
- P28 # only in column 0: api::tsv_only_skips_comments_that_start_in_column_zero
- P29 blank lines skipped, BOM kept, cells borrow: hand check: pack.rs:92
- P30 tsv None for unlisted, non-UTF-8: api::text_and_tsv_of_an_unlisted_name_are_none, tsv_of_non_utf8_bytes_is_none
- P31 clone is deep: api::pack_clone_serves_the_same_bytes
- P32 from_parts validates and hashes: api::from_parts_validates_the_manifest_before_looking_for_files
- P33 parse_manifest validates; three error kinds: hand check: manifest.rs:20
- P34 manifest_to_toml does not validate: api::manifest_to_toml_does_not_validate_but_parse_manifest_then_refuses
- P35 writes set fields; round-trips: api::manifest_to_toml_roundtrips_url_retrieved_and_two_files
- P36 from_parts: absent Missing, extras dropped: api::from_parts_reports_the_first_missing_file_in_manifest_order, pack::from_parts_verifies_and_keeps_only_listed_files

## lexicon

- L1 root, no features, deps not re-exported: hand check: lib.rs, Cargo.toml
- L2 signatures, derives, variants: hand check: inventory.rs, taxonomy.rs, vectors.rs
- L3 ids only from InMemoryInventory: hand check: inventory.rs:8
- L4 distance is raw edit distance: lexicon::damerau_levenshtein_counts_a_swap_as_one_edit
- L5 one reason per score, id pattern: hand check: strings.rs, tokens.rs, taxonomy.rs, vectors.rs
- L6 lang matches exactly: hand check: inventory.rs:201
- L7 empty gloss is None: lexicon::inventory_lookup_relations_and_inverses
- L8 columns, lemma splitting: hand check: inventory.rs:141
- L9 manifest keys; extras ignored: hand check: pack/src/manifest.rs:20
- L10 taxonomy follows hypernym: hand check: taxonomy.rs:11
- L11 two empty strings score 1: lexicon::string_measures_known_values
- L12 incomparable: 0 with id: lexicon::cosine_over_a_caller_supplied_embedder, taxonomy_information_content
- L13 empty vectors are zero vectors: hand check: vectors.rs:31
- L14 nothing panics or errors: UNTESTED: universal absence
- L15 SenseInventory object-safe: hand check: taxonomy.rs:91
- L16 taxonomy measures not Send/Sync: hand check: taxonomy.rs:91
- L17 tags canonicalised: hand check: core/src/lang.rs:17
- L18 measure reasons have no span: hand check: strings.rs, taxonomy.rs (Reason::new)
- L19 Relation::parse never fails: hand check: inventory.rs:33
- L20 negative cosine scores 0: lexicon::cosine_over_a_caller_supplied_embedder
- L21 BadRow only for column count: hand check: inventory.rs:135
- L22 MissingFile: unlisted or non-UTF-8: hand check: inventory.rs:127
- L23 UnknownKey: lexicon::inventory_refuses_bad_packs
- L24 relation word never errors: hand check: inventory.rs:33
- L25 no header row; # skipped: hand check: pack/src/pack.rs:96
- L26 senses case-sensitive: lexicon::inventory_lookup_relations_and_inverses
- L27 inverse and symmetric links: lexicon::inventory_lookup_relations_and_inverses, boundaries::every_relation_has_the_right_inverse
- L28 direct targets, row order, only relations deduplicated: hand check: inventory.rs:183
- L29 cycle-safe: lexicon::cyclic_hypernyms_terminate
- L30 several parents: hand check: taxonomy.rs:11
- L31 empty-set results; Containment direction: lexicon::token_set_measures
- L32 scalar values, no normalisation: hand check: strings.rs:4
- L33 Dice short strings: boundaries::dice_names_the_short_string_rule_when_either_side_is_short
- L34 boost only from Jaro 0.7: lexicon::jaro_winkler_gives_no_prefix_boost_below_jaro_0_7
- L35 scale 0.1, prefix cap 4: hand check: strings.rs:147
- L36 foreign SenseId behaviour: lexicon::readme_claims::a_sense_id_from_another_inventory_does_not_panic

## value

- V1 root, Decimal re-export, no features, deps: hand check: lib.rs, Cargo.toml
- V2 signatures, derives, variants; no serde: hand check: numbers.rs, units.rs, dates.rs, error.rs
- V3 core types as described: hand check: core/src, ant-trace
- V4 new() has no words or months; numeric dates parse: value::textual_dates
- V5 the three ConvertError cases: value::conversions_are_exact
- V6 conversion formula: value::conversions_are_exact
- V7 rounding unflagged: hand check: units.rs:152
- V8 ambiguous two readings; same day and month one: value::ambiguous_numeric_dates_return_every_reading
- V9 word value ranges: value::number_word_packs_are_validated
- V10 connector value optional: hand check: numbers.rs:80
- V11 columns of the other files: hand check: units.rs, dates.rs:80
- V12 text order: hand check: numbers.rs:340, units.rs:180
- V13 day-first first: value::ambiguous_numeric_dates_return_every_reading
- V14 unit surfaces exact, no plurals: value::quantities_in_text
- V15 one space or U+00A0, not tab: hand check: units.rs:188
- V16 5km not a number: value::digit_numbers
- V17 quantities take 5km, words: value::quantities_in_text
- V18 unit boundary; 5 km/h no match: value::quantities_in_text, readme_claims::a_compound_unit_is_not_read_unless_the_pack_lists_it
- V19 signs; words not negative: hand check: numbers.rs:136
- V20 group digit counts: value::digit_numbers
- V21 space group; decimal in groups: hand check: numbers.rs:151
- V22 word joiners, one connector: hand check: numbers.rs:223
- V23 word combination rules: value::spelled_out_numbers, boundaries::zero_after_tens_and_a_repeated_scale_do_not_combine
- V24 words, months any case: value::spelled_out_numbers, textual_dates
- V25 connectors, ordinals any case: hand check: dates.rs:60
- V26 impossible dates dropped: value::textual_dates, ambiguous_numeric_dates_return_every_reading
- V27 manifest keys; sample packs: hand check: pack/src/manifest.rs:20
- V28 parser reasons have the match span: boundaries::every_reason_of_a_found_value_points_at_its_span, every_reason_of_a_date_points_at_the_whole_match
- V29 convert reason has no span: hand check: units.rs:152
- V30 with_month panics: hand check: dates.rs:54
- V31 ConflictingUnit: value::unit_packs_are_validated
- V32 repeated surface takes last id: hand check: units.rs:53
- V33 zero factor accepted; into it Overflow: hand check: units.rs:149
- V34 from_pack rejects zero factor: value::unit_packs_are_validated
- V35 convert: one reason: hand check: units.rs:152
- V36 four-digit years only: value::ambiguous_numeric_dates_return_every_reading
- V37 readings have a month: hand check: dates.rs:229
- V38 listed date forms: value::iso_dates_and_calendar_validity, textual_dates
- V39 connector in day-first: en_packs::spanish_calendar_pack_reads_connector_dates
- V40 ordinals both orders; 29 February: value::textual_dates
- V41 parsers independent: hand check: numbers.rs:322
- V42 longest unit, no overlap; dates likewise: hand check: units.rs:212, dates.rs:273
- V43 file syntax rules: hand check: pack/src/pack.rs:96, numbers.rs:80
- X2 numbers beyond `Decimal`'s range are skipped, digits and spelled: value::a_spelled_number_beyond_decimal_range_is_skipped_and_does_not_panic

## cues

- Q1 root, no features, deps not re-exported: hand check: lib.rs, Cargo.toml
- Q2 signatures, variants, derives, dependency types: hand check: find.rs, rules.rs
- Q3 window at least 1: api::a_zero_window_is_raised_to_one_token
- Q4 pseudo: suppressed, still returned: cues::pseudo_cues_suppress_but_stay_visible
- Q5 pseudo alone returns nothing: hand check: find.rs:22
- Q6 optional files: column 0: hand check: rules.rs:194
- Q7 kind words: api::pack_kind_words_are_trimmed_lowercased_and_unknown_ones_kept_as_other
- Q8 pack strength range: api::a_strength_outside_zero_to_one_in_a_pack_is_rejected
- Q9 longest phrase wins: api::the_longest_phrase_wins_and_consumes_the_shorter_one
- Q10 case rules; ends exact: api::a_cue_phrase_is_lowercased_and_matches_any_case_in_the_text, a_pseudo_phrase_is_case_insensitive, a_terminator_is_matched_case_insensitively, a_custom_sentence_end_word_is_matched_exactly_not_case_folded
- Q11 whitespace ignored: cues::case_and_spacing_do_not_matter
- Q12 scope excludes cue, terminators, ends: api::a_backward_scope_is_cut_by_a_terminator, a_backward_scope_is_cut_by_a_sentence_end
- Q13 scope: first to last token: api::a_found_cue_has_the_documented_fields
- Q14 empty window reasons: api::a_forward_cue_at_the_very_end_has_an_empty_scope, a_backward_cue_as_the_first_token_has_no_scope_and_the_edge_reason
- Q15 reason order; suppressed keeps scope: api::a_pseudo_cue_suppresses_but_keeps_the_scope_and_the_reasons_in_order
- Q16 reason spans: api::a_pseudo_phrase_starting_before_the_cue_suppresses_it, the_scope_reason_carries_the_scope_span
- Q17 phrase splitting; multi-word terminator never matches: hand check: rules.rs:86, find.rs:124
- Q18 with_ends replaces: api::with_ends_replaces_the_default_sentence_ends
- Q19 new() = default(): hand check: rules.rs:58
- Q20 blank phrases ignored: api::a_blank_cue_phrase_is_ignored, a_blank_pseudo_phrase_is_ignored
- Q21 WrongKind holds kind: api::a_wrong_pack_kind_is_reported_with_the_kind_found
- Q22 BadRow cases: cues::pack_validation
- Q23 no cues.tsv: MissingFile: api::a_pack_without_cues_tsv_is_reported_missing
- Q24 non-UTF-8 handling; I/O only in open: hand check: rules.rs:143
- Q25 manifest requirements: hand check: core/src/pack.rs:72
- Q26 comments, unlisted files: hand check: pack/src/pack.rs:96
- Q27 direction trimmed, case-sensitive; no lang needed: hand check: rules.rs:159
- Q28 optional files may be absent: api::a_pack_with_only_cues_tsv_loads_with_default_ends
- Q29 empty ends.tsv replaces defaults: hand check: rules.rs:199
- Q30 phrase matches consecutive tokens: cues::case_and_spacing_do_not_matter
- Q31 suppressed only if wholly inside: api::a_pseudo_phrase_shorter_than_the_cue_does_not_suppress_it
- Q32 own tokens consumed; scopes overlap: cues::a_cue_consumes_its_own_tokens, api::adjacent_cues_each_get_a_scope_that_may_contain_the_other_cue
- Q33 text order: api::adjacent_cues_each_get_a_scope_that_may_contain_the_other_cue
- Q34 kind unchanged; strength and terminators do not affect matching: hand check: rules.rs:104, find.rs:38
- Q35 last duplicate wins: hand check: find.rs:38
