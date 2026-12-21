# SemanticAnt

Comprehensive tool libraries covering the whole field of semantics and semantic analysis.

**Status: step 1 is built and all six crates are published on crates.io at 0.1.2 (2026-11-20, tag `v0.1.2`).** The name
`semanticant` is reserved at 0.0.0. Design and decisions: `docs/SPEC-STEP1.md`; changes: `CHANGELOG.md` (entries under "Unreleased" are on `main` but not yet published); data packs: `packs/README.md`.

| Crate | Does |
|---|---|
| [`semanticant-core`](crates/semanticant-core/README.md) | `Reason`, `Verdict`, `Span`, `LangTag`, `Provenance`, pack manifest types |
| [`semanticant-text`](crates/semanticant-text/README.md) | normalisation, case folding, tokens, sentences |
| [`semanticant-pack`](crates/semanticant-pack/README.md) | loader for versioned, checksummed data packs |
| [`semanticant-lexicon`](crates/semanticant-lexicon/README.md) | sense inventories; string, token-set, taxonomy and embedding-based similarity |
| [`semanticant-value`](crates/semanticant-value/README.md) | numbers, quantities and units, dates, times |
| [`semanticant-cues`](crates/semanticant-cues/README.md) | negation, modality and hedge cues with scope |

## Quickstart

Add the crates you need (`semanticant-value` reads numbers and dates; `semanticant-pack` loads the data that drives it):

```toml
[dependencies]
semanticant-value = "0.1"
semanticant-pack = "0.1"
```

Nothing is hard-coded to a language: the words come from a data **pack**. The packs live in this repository under `packs/` (they are not inside the crates), so a program that depends only on the crates.io versions has no packs until you get them: `git clone https://github.com/ThinkersJournal/semanticant` (or download the `packs/` directory from it) and open the pack by its path on disk. Then hand the rules to a parser:

```rust
use semanticant_pack::Pack;
use std::path::Path;
use semanticant_value::{CalendarRules, NumberRules, parse_dates, parse_numbers};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    # std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))?;
    let numbers = NumberRules::from_pack(&Pack::open(Path::new("packs/en/number-words"))?, '.', &[','])?;
    let calendar = CalendarRules::from_pack(&Pack::open(Path::new("packs/en/calendar"))?)?;
    let text = "Meet me on March 3rd, 2026, bring twenty-one chairs.";

    for n in parse_numbers(text, &numbers) {
        // `n.value.value` is a `rust_decimal::Decimal`; `n.value.span` is the byte range in `text`.
        println!("number {} at {}..{}", n.value.value, n.value.span.start(), n.value.span.end());
    }
    for d in parse_dates(text, &calendar) {
        // Ambiguous dates return several readings; each carries the reasons for it.
        for r in &d.readings {
            println!("date {:?}-{:?}-{:?}, {} reason(s)", r.value.year, r.value.month, r.value.day, r.reasons.len());
        }
    }
    Ok(())
}
```

For that sentence the date parser reports 2026-03-03 (with "3rd" read as part of the date) and the number parser reports `21` from "twenty-one"; it also reports the `2026` inside the date, so a caller that wants only free-standing numbers drops numbers whose span lies inside a date span. Times such as "5 pm" come from `parse_times`, which the example does not call.  

### Finding cues

Negation, modality and hedge cues need three more crates (`semanticant-text` splits the text into tokens, `semanticant-cues` finds the cues, `semanticant-core` has the `LangTag`); the cue lists come from the `packs/en/cues` pack. A language tag is always required and never defaulted.

```rust
use semanticant_core::LangTag;
use semanticant_cues::{CueRules, find_cues};
use semanticant_pack::Pack;
use semanticant_text::{Segmenter, UaxSegmenter};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    # std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))?;
    let text = "I do not think this is probably fine, but it never failed.";
    let lang = LangTag::parse("en")?;
    let rules = CueRules::from_pack(&Pack::open(Path::new("packs/en/cues"))?)?;
    let tokens = UaxSegmenter::default().tokens(text, &lang);
    for v in find_cues(&tokens, &rules) {
        let cue = &v.value;
        let scope = cue.scope.map(|s| &text[s.start()..s.end()]).unwrap_or("-");
        // Prints e.g. `Negation cue="not" scope="think this is probably"`; `v.reasons` says why.
        println!("{:?} cue={:?} scope={:?}", cue.kind, &text[cue.span.start()..cue.span.end()], scope);
    }
    Ok(())
}
```

Next: `crates/semanticant-value/README.md` lists what `-value` reads and does not read, and `crates/semanticant-value/RULES.md` has the pack file formats and the stable reason ids. Units, quantities and times are `parse_quantities`, `convert` and `parse_times` in the same crate. Every result is a `Verdict` carrying its `Reason`s.

Part of the field-library layer of the AnalysAnt family: these libraries are toolsets that AnalysAnt's lenses (and other projects, such as
SageAnt) use as dependencies. The standing rule (CireSnave, 2026-11-18): if a project needs a tool that falls in this field, the tool is
built here and used as a dependency by the project that needs it.

Licence: MIT OR Apache-2.0.
