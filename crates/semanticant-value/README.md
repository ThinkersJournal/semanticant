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
* Getting the inputs: `Pack::open(Path::new("dir"))?` from `semanticant-pack`; `Span`, `Verdict` and `Reason` are `semanticant-core` types (add `semanticant-core` and `semanticant-pack` at `0.2`; only `Decimal` is re-exported here). `Verdict<T>` has public `value: T` and `reasons: Vec<Reason>`; `Reason` has a rule id, a note and an optional span. `Span` has private fields (`start()`, `end()`, `len()`).
* Builders: `NumberRules::with_word(&str, WordKind)` (`WordKind` is `Unit(u32)`, `Tens(u32)` or `Scale(u64)`) and `with_connector(&str)`; `UnitTable::with_unit(surface, id, UnitDef { dimension: String, factor: Decimal, offset: Decimal }) -> Result<UnitTable, ValueError>`; `CalendarRules::with_month(&str, u8)`, `with_ordinal`, `with_connector`, `with_am`, `with_pm`. `decimal` and `groups` (the thousands separators) are always supplied by the caller. `Quantity` has public fields, so build it with a struct literal; `convert`'s `to` is a unit id from the table, and its verdict carries one reason `value.unit.convert`.
* `ValueError` and `ConvertError` derive `Debug`, `Clone`, `PartialEq`, `Eq` and implement `Display` and `Error`; `Found`, `Quantity` and `UnitDef` derive `Debug`, `Clone`, `PartialEq`, `Eq`; `PartialDate` and `TimeOfDay` also `Copy` and `Hash`; `DateMatch` derives `Debug`, `Clone`, `PartialEq`. There is no serde and no conversion to `jiff` types. Only four-digit years are read; a result's `month` is always `Some` when `day` is.
* `parse_times` matches `H:MM`, `H:MM:SS`, and `H` or `H:MM` followed by an am/pm marker (`3pm` and `3 pm`); a bare `3` does not match. The parsers run independently: `parse_numbers` also returns the `5` in `5 km`, `parse_quantities` takes the longest unit surface without overlaps, `parse_dates` is non-overlapping. Pack rows have no header, blank and `#` lines are skipped, and there is no quoting (split on tab); `months.tsv` has one row per spelling (several rows may share a month), the calendar's connector words are in `connectors.tsv`, and a number-words pack lists connectors as `words.tsv` rows of kind `connector`. Edition 2024, Rust 1.88.

Licence: MIT OR Apache-2.0.
