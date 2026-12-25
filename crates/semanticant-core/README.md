# semanticant-core

Tiny shared types for [SemanticAnt](https://github.com/ThinkersJournal/semanticant): `Span`, `LangTag`, `Reason`, `Verdict`, `Provenance`
and the data-pack `Manifest` with its validation. One dependency, `ant-trace` (`Reason`, `Verdict`, `ByteRange`); `#![forbid(unsafe_code)]`; no model; no language hard-coded.

Stable identifiers are intentionally not here (global identity belongs to OntologicAnt). Reason rule ids are listed in `RULES.md`.

## Quick tour

Every fallible constructor returns `Result<_, CoreError>`; `CoreError` implements `std::error::Error` and names the offending input.

```rust
use semanticant_core::{CoreError, LangTag, Reason, Span, Verdict};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = "Dr. Smith arrived.";

    // A Span is a half-open BYTE range into the original text. start > end is an error.
    let name = Span::new(0, 9)?;
    assert_eq!(name.slice(text), Some("Dr. Smith"));
    assert_eq!(name.len(), 9);
    assert_eq!(Span::new(5, 2), Err(CoreError::InvalidSpan { start: 5, end: 2 }));
    // slice returns None when the range is out of bounds or not on a char boundary.
    assert_eq!(Span::new(0, 99)?.slice(text), None);

    // Spans compare and combine: contains, overlaps (shares at least one byte), union.
    let abbr = Span::new(0, 3)?;
    assert!(name.contains(&abbr) && name.overlaps(&abbr));
    assert_eq!(abbr.union(&Span::new(5, 9)?), name);

    // A LangTag is checked for shape only (no registry lookup) and stored in canonical case.
    assert_eq!(LangTag::parse("zh-hant-tw")?.as_str(), "zh-Hant-TW");
    assert_eq!(LangTag::parse("en-GB")?.language(), "en");
    assert!(LangTag::parse("not a tag").is_err());
    // There is no default language: say "und" when you do not know.
    assert_eq!(LangTag::UNDETERMINED, "und");

    // A Verdict is a value plus the reasons for it, in the order the rules fired.
    let v = Verdict::new(false)
        .because(Reason::at("text.sentence.abbreviation", abbr, "'Dr.' is an abbreviation"));
    assert!(!v.value);
    assert_eq!(v.reasons[0].rule, "text.sentence.abbreviation");
    assert_eq!(v.reasons[0].span, Some(abbr));
    Ok(())
}
```

## What each type promises

- `Span`: byte offsets, half-open, `start <= end`. Always slice with `Span::slice`, which never panics.
- `LangTag`: BCP 47 shaped, canonical case (language lower, script Title, region UPPER). Not checked against the IANA registry.
- `Reason`: `rule` is a stable identifier you may match on; `note` is English text for humans and may change. `span` is optional.
- `Verdict<T>`: public fields `value` and `reasons`; `map` keeps the reasons, `and_then` appends the next verdict's reasons.
- `Provenance` and `Manifest`: `validate()` refuses an incomplete record (empty source, credit or licence; a licence that is not shaped like an SPDX expression; a date that is not `YYYY-MM-DD`; unknown schema; no files; duplicate or unsafe file names). The licence check is a shape check, not a licence-list lookup.

Licence: MIT OR Apache-2.0.
