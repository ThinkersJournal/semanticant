# semanticant-core

Tiny shared types for [SemanticAnt](https://github.com/ThinkersJournal/semanticant): `Span`, `LangTag`, `Reason`, `Verdict`, `Provenance`
and the data-pack `Manifest` with its validation. One dependency, `ant-trace` (`Reason`, `Verdict`, `ByteRange`); `#![forbid(unsafe_code)]`; no model; no language hard-coded.

Stable identifiers are intentionally not here (global identity belongs to OntologicAnt). `RULES.md` has the rule-id convention; each tool crate lists its ids in its own.

## Quick tour

Every fallible constructor of this crate's own types returns `Result<_, CoreError>` (`ByteRange`, from `ant-trace`, has its own error: see below); `CoreError` implements `std::error::Error` and names the offending input.

```rust
use semanticant_core::{ByteRange, CoreError, LangTag, Reason, Span, Verdict};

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
    // Reason::at takes a Span (or a ByteRange); the stored span is a ByteRange.
    assert_eq!(v.reasons[0].span, Some(ByteRange::from(abbr)));
    // To quote the text a reason is about, take the ByteRange and use str::get (ByteRange has no slice).
    let b = v.reasons[0].span.unwrap();
    assert_eq!(text.get(b.start()..b.end()), Some("Dr."));
    Ok(())
}
```

## A data-pack manifest

`Manifest`, `FileEntry` and `Sha256Hex` live in the `pack` module (`semanticant_core::pack`); `Provenance` is at the crate root. `Manifest` and `Provenance` have public fields and no constructor or `Default`: build them as struct literals. `validate()` returns `Result<(), CoreError>`.

```rust
use semanticant_core::pack::{FileEntry, Manifest, Sha256Hex, SCHEMA_VERSION};
use semanticant_core::{CoreError, LangTag, Provenance};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest {
        name: "demo-abbrevs".to_string(),
        version: "1.0.0".to_string(),   // the pack's own version, not the crate's
        kind: "abbreviations".to_string(), // free text, must not be empty
        schema: SCHEMA_VERSION,         // must equal SCHEMA_VERSION (1)
        lang: Some(LangTag::parse("en-GB")?), // None for language-independent data
        provenance: Provenance {
            source: "Demo list".to_string(),
            licence: "CC-BY-4.0".to_string(), // SPDX expression, shape-checked
            credit: "Demo Authors".to_string(),
            url: None,
            retrieved: Some("2026-12-01".to_string()), // YYYY-MM-DD
        },
        files: vec![FileEntry {
            name: "abbrevs.txt".to_string(), // relative, '/'-separated, no '..'
            sha256: Sha256Hex::parse(&"ab".repeat(32))?, // 64 lowercase hex digits
        }],
    };
    manifest.validate()?;

    // Each way to be refused has its own CoreError variant, and the message names the input.
    let mut bad = manifest.clone();
    bad.files[0].name = "../x".to_string();
    assert_eq!(bad.validate(), Err(CoreError::InvalidFileName("../x".to_string())));

    let mut bad = manifest.clone();
    bad.provenance.licence = "MIT OR".to_string();
    assert!(matches!(bad.validate(), Err(CoreError::InvalidLicence(_))));
    assert_eq!(Sha256Hex::parse("ABC"), Err(CoreError::InvalidChecksum("ABC".to_string())));
    Ok(())
}
```

`Verdict::and_then(f)` takes `f: FnOnce(T) -> Verdict<U>` and returns the second verdict's value with both verdicts' reasons, first then second. `Reason::new(rule, note)` is `Reason::at` without a span.

## What each type promises

- `Span`: byte offsets, half-open, `start <= end`. Always slice with `Span::slice`, which never panics.
- `LangTag`: BCP 47 shaped, canonical case (language lower, script Title, region UPPER). Not checked against the IANA registry.
- `Reason` (`Debug`, `Clone`, `PartialEq`, `Eq`): `rule: &'static str` is a stable identifier you may match on; `note: String` is English text for humans and may change. `span` is optional and is an `Option<ByteRange>` (`ByteRange` is `Copy` and has `Debug`, `PartialEq`, `Eq`, `Hash`, `Ord`, so `==` works on it; `ByteRange::from(span)` converts a `Span`; `ByteRange`'s methods are `new`, `start()` and `end()` (no `slice`), no `Display`: quote with `text.get(r.start()..r.end())`). All three fields are `pub` and `Reason` is not `#[non_exhaustive]`, so a struct literal works.
- `Verdict<T>` (`Debug`, `Clone` and `PartialEq` when `T` is; not `Eq`): public fields `value: T` and `reasons: Vec<Reason>`; `new` starts with no reasons; `because(self, Reason) -> Self` adds one; `map` keeps the reasons, `and_then` appends the next verdict's reasons; no `Default`.
- `Provenance` and `Manifest`: `validate()` refuses an incomplete record (empty source, credit or licence; a licence that is not shaped like an SPDX expression; a date that is not `YYYY-MM-DD`; unknown schema; no files; duplicate or unsafe file names). The licence check is a shape check, not a licence-list lookup.

## Types at a glance

Add `semanticant-core = "0.2"`; no feature flags. `Reason`, `Verdict` and `ByteRange` are re-exported from `ant-trace`, so no direct `ant-trace` dependency is needed. Every path above is `semanticant_core::{...}`, and the manifest types are in `semanticant_core::pack`.

- Offsets are `usize` byte offsets. `Span` is `Copy` and derives `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`; read it with `start()`, `end()`, `len()`, `is_empty()`, `slice<'a>(&self, &'a str) -> Option<&'a str>` (the fields are private, `Span::new` is the only constructor).
- `CoreError` derives `Debug`, `Clone`, `PartialEq`, `Eq` (no `Hash`), is not `#[non_exhaustive]`, and has these variants: `InvalidSpan { start, end }`, `InvalidLangTag(String)`, `EmptyField(&'static str)`, `InvalidLicence(String)`, `InvalidDate(String)` (these two hold the whole licence expression or date string as given), `InvalidChecksum(String)`, `InvalidFileName(String)`, `DuplicateFile(String)` (the repeated file name), `UnsupportedSchema(u32)` (the schema number found). `validate()` uses `EmptyField` with `"name"`, `"version"`, `"kind"`, `"source"`, `"credit"` or `"licence"` (empty or whitespace-only), or `"files"` (empty list).
- `ByteRange::new(start, end)` (also `TryFrom<(usize, usize)>`) refuses `start > end` with `ant_trace::InvalidRange`, which implements `std::error::Error` (so `?` works) but is not re-exported here: depend on `ant-trace` (`0.1.1`) only if you need to name it. There is no `From<ByteRange> for Span`: use `Span::new(r.start(), r.end())`.
- `Span` and `ByteRange` order by `start`, then `end`.
- `LangTag::UNDETERMINED` is a `&'static str` (`"und"`), not a `LangTag`; `LangTag::parse` takes `&str` and returns `Result<LangTag, CoreError>`; a refusal is `InvalidLangTag` holding the input as given. `FromStr::Err` is `CoreError`.
- `LangTag` implements `Debug`, `Clone` (not `Copy`), `Display`, `FromStr`, `Eq`, `Hash` and `Ord` (usable as a map key); `language()` returns `&str`; `Display` writes the same string as `as_str()`; no `PartialEq<str>`; there are no script or region accessors.
- `Span::overlaps` is false for adjacent spans (`0..3` and `3..5`); an empty span strictly inside another does count as overlapping it, but an empty span at either end of another does not, and two empty spans never overlap, even equal ones; `union` is the hull and covers any gap. `Manifest`, `Provenance` and `FileEntry` are plain structs, not `#[non_exhaustive]` (`Manifest`, `Provenance`, `FileEntry` derive `Debug`, `Clone`, `PartialEq`, `Eq`, no `Default`); `Manifest.schema` is `u32`, `SCHEMA_VERSION` is `1u32`, `lang` is `Option<LangTag>`, `files` is `Vec<FileEntry>`, and `Provenance.url` and `retrieved` are `Option<String>`.
- `Sha256Hex` has `parse(&str)` and `as_str()` and rejects uppercase; core has no hashing, no `pack.toml` parsing and no serde (see `semanticant-pack`).
- `Span::contains` is inclusive (equal spans contain each other); `contains`, `overlaps` take `&Span` and return `bool`, `union` returns `Span`. `Reason::at(rule: &'static str, span: impl Into<ByteRange>, note: impl Into<String>)` and `Reason::new(rule: &'static str, note: impl Into<String>)`; `Verdict::map(self, f: impl FnOnce(T) -> U) -> Verdict<U>` and `and_then(self, ...)` consume the verdict. `Sha256Hex` derives `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash` (no `Display`, `Ord` or `Default`).
- Validation detail: the date must be `dddd-dd-dd` with month 1-12 and day 1-31 (`2026-13-45` is refused, `2026-02-31` is not); a licence is tokens of `[A-Za-z0-9.+:-]` joined by uppercase `AND`, `OR` or `WITH`, with balanced parentheses and no empty operand (lowercase `or` is refused; there is no licence list lookup); duplicate file names are detected by exact, case-sensitive comparison; `version` only has to be non-empty. `LangTag::parse` accepts `und`; the first subtag must be 2-3 or 5-8 ASCII letters, later subtags 1-8 letters or digits (`es-419` is fine); a 4-letter alphabetic subtag directly after the language is Title-cased and a 2-letter alphabetic subtag upper-cased; all other subtags are lower-cased. Edition 2024, Rust 1.88, `std` required.
- `Manifest::validate` checks, in order: schema, non-empty name, version and kind, provenance (source, credit, licence shape, date), a non-empty file list, then each file name followed by the duplicate check. A file name is refused if it is empty, starts with `/`, or contains `\`, `:`, NUL, an empty segment or a `.` or `..` segment. Core defines no rule ids of its own and does not check rule ids.

Licence: MIT OR Apache-2.0.
