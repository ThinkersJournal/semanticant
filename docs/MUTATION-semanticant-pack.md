# Mutation record: semanticant-pack

cargo-mutants over `semanticant-pack` on main before `tests/api.rs` existed, first run `--no-shuffle -j 1` with the crate's own tests only; the rerun (`--iterate`, missed mutants only) was at main `2a14c6d` (0.1.9), which carries `crates/semanticant-pack/tests/api.rs` (64 tests).

## Counts

First run: 37 mutants, 27 caught, 4 missed, 6 unviable, 0 timeouts (27 + 4 + 6 = 37).
Rerun on `2a14c6d`: 4 tested, 4 caught, 0 missed.

## The 4 missed in the first run

All four are in `error.rs`, where no test had read the messages or `source()` of a `PackError`.

| Mutant | Verdict | Killed by |
|---|---|---|
| error.rs:37:9 (`Display for PackError` returns `Ok(Default::default())`) | killed | `checksum_mismatch_display_names_file_and_both_digests` and three other tests that read the message |
| error.rs:60:9 (`source` returns `None`) | killed | `pack_error_io_display_and_source`, `pack_error_invalid_display_and_source_is_the_core_error`, `open_refuses_a_directory_without_a_manifest_naming_the_path` |
| error.rs:61:13 (delete the `Io` arm of `source`) | killed | `pack_error_io_display_and_source`, `open_refuses_a_directory_without_a_manifest_naming_the_path` |
| error.rs:62:13 (delete the `Invalid` arm of `source`) | killed | `pack_error_invalid_display_and_source_is_the_core_error` |

Test names come from the failing-test lines in the rerun's per-mutant logs. No survivor remains.

## Unviable

6 mutants did not compile (`Default::default()` for types without `Default`, `Box::leak` of a defaulted error). They are not counted as caught.
