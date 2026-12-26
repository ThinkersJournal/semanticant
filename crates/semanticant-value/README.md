# semanticant-value

Part of [SemanticAnt](https://github.com/ThinkersJournal/semanticant). Turns text into canonical values, driven by data (packs), never by a hard-coded language:

* `parse_numbers`: digits (sign, group separators, decimals) and spelled-out numbers from a word list (`NumberRules`). Values are `rust_decimal::Decimal`.
* `parse_quantities` / `convert`: a number followed by a unit surface from a `UnitTable`; conversion uses exact decimal factors (and offsets for temperature).
* `parse_dates` / `parse_times`: dates that may be partial (never padded), ambiguous `03/04/2026` returns BOTH readings with reasons; calendar validity is checked with `jiff`.

Every result carries `Reason`s (ids in [RULES.md](RULES.md)). Not covered yet: time zones and offsets, fractions and ranges ("1/2", "3-5"), two-digit years, multipliers like "3 million",
compound units ("km/h" is just a surface form if the pack lists it). Numbers beyond `Decimal`'s range are skipped, not clamped.

Pack formats: `number-words` (`words.tsv`), `units` (`units.tsv`), `calendar` (`months.tsv`, optional `ordinals.tsv`, `meridiem.tsv`); see [RULES.md](RULES.md).

## API at a glance

Add `semanticant-value = "0.2"`; everything is at the crate root (`Decimal` is re-exported, no separate `rust_decimal` dependency is needed), no feature flags. Spans are `semanticant_core::Span` byte ranges into the original text.

* Rules: `NumberRules::from_pack(&Pack, decimal: char, groups: &[char])`, `UnitTable::from_pack(&Pack)`, `CalendarRules::from_pack(&Pack)`, each `-> Result<_, ValueError>`; `NumberRules::new(decimal, groups)`, `UnitTable::new()` and `CalendarRules::new()` plus their `with_*` methods build rules in code.
* `parse_numbers(text, &NumberRules) -> Vec<Verdict<Found<Decimal>>>`; `Found<T> { span: Span, value: T }`.
* `parse_quantities(text, &NumberRules, &UnitTable) -> Vec<Verdict<Found<Quantity>>>`; `Quantity { value: Decimal, unit: String }` (`unit` is the pack's unit id).
* `convert(q: &Quantity, to: &str, table: &UnitTable) -> Result<Verdict<Decimal>, ConvertError>`; `ConvertError` is `UnknownUnit`, `DimensionMismatch` or `Overflow`.
* `parse_dates(text, &CalendarRules) -> Vec<DateMatch>`; `DateMatch { span, readings: Vec<Verdict<PartialDate>> }`, one reading per interpretation (an ambiguous `03/04/2026` has two). `PartialDate { year: Option<i32>, month: Option<u8>, day: Option<u8> }`.
* `parse_times(text, &CalendarRules) -> Vec<Verdict<Found<TimeOfDay>>>`; `TimeOfDay { hour, minute, second: u8 }` on a 24-hour clock.
* `ValueError` is the pack-loading error type. All result types derive `Debug` and `Clone`.
* Pack rows (tab-separated): `words.tsv` is `word`, `unit`/`tens`/`scale`/`connector`, `value`; `units.tsv` is `surface`, `id`, `dimension`, `factor` and an optional `offset`; `months.tsv` is `name`, `1`..`12`; `meridiem.tsv` is `word`, `am`/`pm`; `ordinals.tsv` and the connectors file take one word per row.
* Results come in text order. An ambiguous numeric date returns its day-first reading before its month-first one (not configurable). Unit surfaces match case-sensitively and exactly as listed (no plural handling); a number may be separated from its unit by at most one space. Numbers that overflow `Decimal` are skipped silently (no result, no reason); digit runs glued to a letter (`5km`) are not numbers for `parse_numbers`; digits take a leading `-`, `+` or `−`, spelled-out numbers have no negatives.

Licence: MIT OR Apache-2.0.
