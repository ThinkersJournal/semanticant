# README claims: `semanticant-pack`

One row per sentence of `crates/semanticant-pack/README.md` that states behaviour, at `origin/main`
`3faa851`. Tests: `crates/semanticant-pack/tests/{api,pack,readme_claims}.rs`.

| # | README sentence (short) | Pinned by |
|---|-------------------------|-----------|
| 1 | Loads data packs: a directory with `pack.toml` and the files it lists | `pack.rs::opens_a_good_pack_and_reads_tsv`; `readme_claims::the_readme_example_opens_as_a_pack_once_its_file_exists` |
| 2 | "(JSON Lines or TSV text in step 1)" | FALSE on `3faa851`: the loader has `file`, `text` and `tsv` and no JSON Lines reader. The 0.2.0 PR rewrites the sentence; once it merges this row reads: "`Pack::file` gives the bytes, `Pack::text` UTF-8 text, `Pack::tsv` tab-separated rows" -> `api.rs::text_returns_the_exact_utf8_content`, `tsv_*` (8 tests), `tsv_of_non_utf8_bytes_is_none` |
| 3 | The loader parses the manifest | `api.rs::parse_manifest_*` (20+ tests), `parse_manifest_reads_every_field_exactly` |
| 4 | and validates it (`Manifest::validate`): licence, source and credit required | `api.rs::parse_manifest_rejects_empty_credit_licence_and_source`, `open_refuses_a_manifest_that_lacks_a_licence_without_touching_listed_files`; `pack.rs::pack_without_licence_or_source_is_refused` |
| 5 | no path escapes | `api.rs::from_parts_refuses_every_unsafe_file_name`; `pack.rs::escaping_file_names_are_refused_before_any_read` |
| 6 | reads each listed file | `api.rs::open_serves_nested_files_and_reports_unlisted_and_wrongly_cased_names_as_none`, `open_reports_a_listed_file_in_a_missing_subdirectory_as_missing` |
| 7 | and verifies its SHA-256 before handing out any bytes | `pack.rs::tampered_file_is_refused_naming_both_digests`; `api.rs::open_refuses_a_file_whose_checksum_differs_when_emptied`, `checksum_mismatch_display_names_file_and_both_digests`; `readme_claims::a_changed_byte_means_no_pack_and_no_bytes` |
| 8 | Unlisted files in the directory are ignored | `pack.rs::from_parts_verifies_and_keeps_only_listed_files`; `readme_claims::the_readme_example_opens_as_a_pack_once_its_file_exists` |
| 9 | Symlinks are refused | `pack.rs::symlinked_file_is_refused` is `#[cfg(unix)]` only, so it does not run on a Windows box (a skip is not a pass). The 0.2.0 PR adds `api.rs::open_refuses_a_listed_file_that_is_a_symlink` (unix and windows; prints SKIPPED if the platform cannot create a symlink; red-proven with `pack.rs:42` disabled). On `3faa851` alone: UNTESTED on Windows |
| 10 | The TOML example (keys `schema`, `name`, `version`, `kind`, `lang`, `[provenance]` ..., `[[files]]`) is a real manifest | `readme_claims::the_readme_toml_example_is_a_valid_manifest_with_the_fields_it_shows` (reads the README block, fills the `<64 lowercase hex>` placeholder) |
| 11 | "Worked, tested example ... (it runs as a doctest in CI)" in the root README | `readme_claims::the_linked_root_readme_section_exists` (heading present); that the section runs is hand-checked: `crates/semanticant-examples/src/lib.rs` includes the root README with `include_str!` and `cargo test --workspace` (CI) compiles and runs it |
| 12 | Licence: MIT OR Apache-2.0 | hand-checked: `Cargo.toml` `license` field via workspace; not a behaviour |

Run record for the 4 new tests (`readme_claims.rs`; ticket `bygj3fank`, raw 00:24:25Z, worktree `a6b131c` clean,
`git status` printed; the pack files are the same as at `763ba56`): control GREEN (4 passed). Known-bad each:
README `kind` key renamed -> RED (`a_changed_byte_means_no_pack_and_no_bytes`, `the_readme_example_opens_as_a_pack_once_its_file_exists`,
`the_readme_toml_example_is_a_valid_manifest_with_the_fields_it_shows`); checksum comparison disabled in `pack.rs`
-> RED (`a_changed_byte_means_no_pack_and_no_bytes`); root README heading renamed -> RED
(`the_linked_root_readme_section_exists`). The README sentence "Unlisted files ... are ignored" changed to
"served" stayed GREEN: no test reads that sentence, the behaviour is pinned by `pack.rs::from_parts_verifies_and_keeps_only_listed_files`
(row 8) and the README prose is only checked by hand.
