# Upgrading

One version for the whole project. Pre-1.0, a breaking change bumps the second number (0.1.x to 0.2.0). Each release's changes are in `CHANGELOG.md`.

## 0.1.x

No breaking changes inside 0.1. Additions so far are new measures (`JiangConrath`, `LeacockChodorow`, `DamerauLevenshtein`), new packs, and `CalendarRules::with_connector` with an optional `connectors.tsv` in calendar packs. A calendar pack without `connectors.tsv` parses exactly as before.

Deviations from the spec you may meet: `fold(text, rules)` takes no language argument; `sentences` returns `Vec<Verdict<Span>>`; `-value` returns dates and times as separate matches.
