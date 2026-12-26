# README claims: `semanticant-core`

One row per sentence of `crates/semanticant-core/README.md` that states behaviour, at PR head
`51edcd8` plus the tests added with this file. "doctest" means the README code block itself runs
as a test (`crates/semanticant-examples`, module `core_readme`), so each `assert` in it is a claim
pinned. Test files: `api.rs`, `core.rs`, `readme_claims.rs` under `crates/semanticant-core/tests`.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Tiny shared types: `Span`, `LangTag`, `Reason`, `Verdict`, `Provenance`, `Manifest` with validation | exports used by every test below |
| 2 | One dependency, `ant-trace` | `readme_claims::the_crate_has_exactly_one_dependency_ant_trace` |
| 3 | `#![forbid(unsafe_code)]` | `readme_claims::the_crate_root_forbids_unsafe_code` |
| 4 | No model; no language hard-coded | hand-checked: `src/` reads no model file and holds no per-language table (the only language code is `und`, `LangTag::UNDETERMINED`); an absence has no test |
| 5 | Stable identifiers are not here | hand-checked: `src/` defines no id type; cannot be a test |
| 6 | Reason rule ids are listed in `RULES.md` | hand-checked: `crates/semanticant-core/RULES.md` exists and says this crate emits none |
| 7 | Every fallible constructor returns `Result<_, CoreError>` | doctest (`Span::new`, `LangTag::parse`, `Sha256Hex::parse`); `core.rs::span_rejects_reversed_and_slices_text` |
| 8 | `CoreError` implements `std::error::Error` and names the input | `api.rs::core_error_is_std_error_clone_and_eq`, `api.rs::display_*` (9 tests) |
| 9 | Span: half-open byte range, `start > end` is an error | doctest; `api.rs::span_new_rejects_start_after_end_by_one`, `span_new_accepts_equal_bounds_as_empty` |
| 10 | `slice` returns `None` out of bounds or off a char boundary; never panics | doctest; `api.rs::span_slice_out_of_range_end_is_none`, `span_slice_start_past_text_is_none`, `span_slice_inside_multibyte_char_is_none` |
| 11 | `contains`, `overlaps` (shares at least one byte), `union` | doctest; `api.rs::span_contains_includes_equal_and_edge_cases`, `span_overlaps_is_half_open`, `span_union_covers_both_inputs` |
| 12 | `LangTag`: shape check only, canonical case, `language()` | doctest; `api.rs::langtag_canonical_case_per_subtag_kind`, `langtag_language_is_primary_subtag`, `langtag_rejects_*` |
| 13 | `LangTag` not checked against the IANA registry | hand-checked: no registry data in `src/lang.rs`; shape tests above accept unregistered tags |
| 14 | No default language; `LangTag::UNDETERMINED` is "und" | doctest; `api.rs::langtag_undetermined_constant_is_und_and_parses` |
| 15 | A `Verdict` is a value plus reasons in firing order | doctest; `api.rs::verdict_because_appends_in_order`, `core.rs::verdict_keeps_reasons_in_order` |
| 16 | `Reason::at` takes a `Span` or a `ByteRange`; the stored span is a `ByteRange` | doctest; `readme_claims::reason_at_takes_a_span_or_a_byte_range`; `core.rs::a_span_converts_into_the_byte_range_of_a_reason`; `api.rs::reason_at_records_span` |
| 17 | To quote a reason's text, `text.get(b.start()..b.end())`; `ByteRange` has no `slice` | doctest (quote works); no-`slice` is hand-checked: `grep "fn slice"` over ant-trace 0.1.1 `src/` finds 0 (control: `grep "pub fn start"` finds it) |
| 18 | `Manifest`, `FileEntry`, `Sha256Hex` in `pack`; `Provenance` at the root | doctest imports |
| 19 | `Manifest` and `Provenance`: public fields, no constructor or `Default` | public fields: doctest builds struct literals; no `Default`: `readme_claims::manifest_and_provenance_are_struct_literals_without_default` |
| 20 | `validate()` returns `Result<(), CoreError>` | doctest; `api.rs::manifest_valid_baseline_and_optional_lang` |
| 21 | pack `version` is the pack's own; `kind` free text, must not be empty | `api.rs::pack_kind_is_a_plain_string`, `manifest_empty_name_version_kind_are_reported_in_that_order` |
| 22 | `schema` must equal `SCHEMA_VERSION` (1) | `api.rs::pack_constants_have_documented_values`, `manifest_wrong_schema_zero_and_two_are_unsupported` |
| 23 | `lang` is `None` for language-independent data | `api.rs::manifest_valid_baseline_and_optional_lang` |
| 24 | Licence is an SPDX expression, shape-checked (not a list lookup) | `api.rs::provenance_accepts_well_formed_licences`, `provenance_malformed_licences_carry_input_text`; `core.rs::licence_shape` |
| 25 | `retrieved` is `YYYY-MM-DD` | `api.rs::provenance_bad_dates_carry_input_text`, `provenance_accepts_calendar_shaped_dates_at_edges`; `core.rs::dates` |
| 26 | File name relative, '/'-separated, no `..`; bad names refused with the name | doctest (`../x`); `api.rs::manifest_bad_file_names_are_refused_with_the_name`, `manifest_accepts_safe_file_names`; `core.rs::manifest_file_names_cannot_escape` |
| 27 | `Sha256Hex`: 64 lowercase hex digits | doctest (`ABC`); `api.rs::sha256_accepts_exactly_64_lowercase_hex_and_returns_text`, `sha256_rejects_*` |
| 28 | Each way to be refused has its own `CoreError` variant | `api.rs::display_*`, `manifest_*` tests assert the variant per case |
| 29 | `and_then(f)` takes `FnOnce(T) -> Verdict<U>`, returns the second value with both verdicts' reasons, first then second | `api.rs::verdict_and_then_uses_value_and_accumulates_reasons_in_order`, `verdict_and_then_can_change_value_type`, `verdict_and_then_with_no_reasons_on_either_side_is_empty` |
| 30 | `Reason::new(rule, note)` is `Reason::at` without a span | `api.rs::reason_new_has_no_span_and_owns_note` |
| 31 | `map` keeps the reasons | `api.rs::verdict_map_changes_value_and_keeps_reasons` |
| 32 | `Reason` is `Debug`, `Clone`, `PartialEq`, `Eq`; `rule: &'static str`; `note: String`; `span: Option<ByteRange>` | `readme_claims::reason_has_the_documented_field_types_and_derives` |
| 33 | `ByteRange` is `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Ord`; `==` works | `readme_claims::byte_range_has_the_documented_derives` |
| 34 | `Verdict<T>` is `Debug`, `Clone`, `PartialEq` when `T` is | `readme_claims::verdict_has_the_documented_derives_for_a_partial_eq_value` |
| 35 | `Verdict<T>` is not `Eq` | hand-checked: ant-trace 0.1.1 `reason.rs:60` derives `Debug, Clone, PartialEq` only. a negative trait claim has no test on stable Rust without an extra dev-dependency, so it stays a hand check |
| 36 | `Verdict` public fields `value` and `reasons` | doctest (`v.value`, `v.reasons[0]`) |
| 37 | `Provenance`/`Manifest` `validate()` refuses empty source, credit, licence | `api.rs::provenance_empty_source_is_reported_before_other_empties`, `provenance_empty_credit_is_reported_before_empty_licence`, `provenance_blank_licence_is_empty_field_not_invalid_licence` |
| 38 | validate refuses unknown schema, no files, duplicate or unsafe file names | `api.rs::manifest_wrong_schema_zero_and_two_are_unsupported`, `manifest_empty_files_list_is_refused`, `manifest_duplicate_file_names_the_duplicate`, `manifest_bad_file_names_are_refused_with_the_name` |
| 39 | Span promises: byte offsets, half-open, `start <= end`; always slice with `Span::slice` | rows 9, 10 |

Run record for the 7 new tests (`readme_claims.rs`; ticket `b7w152nhr`, raw 20:22:27Z, tree = `51edcd8`
plus that file, `git status` printed): control GREEN (7 passed). Known-bad each, each RED by name:
extra dependency `sha2` in `Cargo.toml` -> `the_crate_has_exactly_one_dependency_ant_trace`;
`#![forbid(unsafe_code)]` removed -> `the_crate_root_forbids_unsafe_code`;
`Provenance` derives `Default` -> `manifest_and_provenance_are_struct_literals_without_default`.
The three type/derive tests (`reason_has_*`, `byte_range_has_*`, `verdict_has_*`, `reason_at_takes_*`)
are compile-time or equality checks with no runtime known-bad here; their known-bad is removing a
derive in `ant-trace`, which is not ours to edit (rows 32-34 are hand-checked against its 0.1.1 source:
`reason.rs:10` `Debug, Clone, PartialEq, Eq` on `Reason`, `range.rs:10` `Debug, Clone, Copy, PartialEq,
Eq, Hash, PartialOrd, Ord` on `ByteRange`, `reason.rs:60` `Debug, Clone, PartialEq` on `Verdict`).

