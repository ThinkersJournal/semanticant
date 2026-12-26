# Upgrading

One version for the whole project. Pre-1.0, a breaking change bumps the second number (0.1.x to 0.2.0). Each release's changes are in `CHANGELOG.md`.

## 0.2.0 (ant-trace migration; date set when published)

`Reason` and `Verdict` now come from the shared `ant-trace` crate, which `semanticant-core` depends on and re-exports (`semanticant_core::{Reason, Verdict, ByteRange}`). Code that imports them from `semanticant_core` keeps compiling.

- `Reason::span` is `Option<ByteRange>`, not `Option<Span>`. `ByteRange` has `start()` and `end()` like `Span`, but no `slice`, `len`, `contains` or `overlaps`. To quote the evidence: `text.get(r.start()..r.end())`. To get a `Span` back: `Span::new(r.start(), r.end())`.
- A `Reason` built with a struct literal needs `span: Some(span.into())`.
- `Reason::at` takes `impl Into<ByteRange>`: a `Span` still works (`impl From<Span> for ByteRange` is in `semanticant-core`).
- `semanticant-core` is no longer standard-library only: it has one dependency, `ant-trace`.
- Tell-tale compile errors: "no method named `slice` found for struct `ByteRange`", and a mismatched-types error where a `Reason`'s span is passed as a `Span`.

## 0.1.x

No breaking changes inside 0.1. Additions so far are new measures (`JiangConrath`, `LeacockChodorow`, `DamerauLevenshtein`), new packs, and `CalendarRules::with_connector` with an optional `connectors.tsv` in calendar packs. A calendar pack without `connectors.tsv` parses exactly as before.

Deviations from the spec you may meet: `fold(text, rules)` takes no language argument; `sentences` returns `Vec<Verdict<Span>>`; `-value` returns dates and times as separate matches.
