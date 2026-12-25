# Fresh-eyes trial: `semanticant-core` README for 0.2.0

A fresh Sonnet reader (model pinned, never Opus) was given only the README of `semanticant-core`
and no other file of the crate. It wrote a small program from the README alone and compiled it
(`ant-trace` 0.1.1 from crates.io, `semanticant-core` from the working tree). Method: iterate until
no guess is left; a name, path, signature, type or trait learned by guessing or from a compiler
error counts as a gap. Each pass is a new reader; each fix was made in the README and the next
pass read the fixed README.

| Pass | README at | Slot wait | First compile | Result |
|------|-----------|-----------|---------------|--------|
| 1 | `de606ae` (sha256 `7e321cb6...`) | 725 s | ok | 1 gap: the type of `Reason::rule` was not stated (reader guessed `as_ref()`) |
| 2 | `bd384bf` (sha256 `58fa4730...`) | 656 s | ok | 1 gap: `Debug` of `Verdict<T>` was not stated |
| 3 | `ffa0482` (sha256 `572c2fa5...`) | 476 s | ok | no gaps |

Pass 3 program output (printed by the build ticket, not only reported by the reader): `Some("Dr.")`;
`Err(InvalidLicence("MIT OR"))`; `Err(InvalidFileName("../x"))`; rule ids in order
`["rule.one", "rule.two"]`; a reason's span equals `Some(ByteRange::from(span))`; `{:?}` of a
`Reason` and a `Verdict`; a cloned `Verdict` equals the original; `Verdict<f64> == Verdict<f64>`
works and a `Verdict` is not usable as a map key (not `Eq`, no `Hash`).

Fixes made: the README now states `rule: &'static str`, `note: String`, the derives of `Reason`
(`Debug`, `Clone`, `PartialEq`, `Eq`), of `ByteRange` (`Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`,
`Ord`) and of `Verdict<T>` (`Debug`, `Clone`, `PartialEq` when `T` is; not `Eq`), all read from
the `ant-trace` 0.1.1 source.

The pass-3 reader agent kept re-sending its final report after the build had printed; it was stopped by the lane (task stopped, not failed). Its result was taken from the build ticket's own output, not from its report.

Not covered: the other crates' READMEs (earlier trials, recorded in their commits); the reader
did not use `Pack` or anything outside `semanticant-core`.
