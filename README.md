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

In the examples below, a line that starts with `#` inside a code block (the `set_current_dir` line) only lets CI run the example from the repository root: drop it, and run your program from the repository root or give the pack path as an absolute path.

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

### Quantities, units and times

`parse_quantities(text, &numbers, &units)` finds a number (digits or words) followed by a unit and returns `Verdict<Found<Quantity>>`: `q.value.span` is the byte range and `q.value.value` is a `Quantity { value: Decimal, unit: String }` (public fields; `Decimal` is re-exported as `semanticant_value::Decimal`) where `unit` is the unit id from the pack's `units.tsv` (`kg`, `cm`, `day`), not the text. Unit ids are not all base units: `convert(&quantity, "m", &units)` converts to another unit id of the same dimension (`Err(ConvertError)` for another dimension) and returns a `Verdict<Decimal>`. `units.get("cm")` returns `Option<&UnitDef>`: `Some` for a known unit id, `None` otherwise (it takes the id, not the surface text). A `UnitDef` is `{ dimension: String, factor: Decimal, offset: Decimal }` (`dimension` is `"length"`, `factor` the multiplier to the base unit, so a unit is a base unit when its `factor == Decimal::from(1)` and its `offset == Decimal::from(0)`; `g` is a mass unit with factor 0.001, since the mass base is `kg`). You can build a quantity by hand as `Quantity { value: Decimal::from(5), unit: "kg".to_string() }`. `UnitTable` has no way to list its units, so to find the base unit of a dimension use this list instead: the base ids in `packs/en/units` are `m` (length), `kg` (mass), `s` (time), `l` (volume), `F` (temperature) and `B` (data). `parse_times(text, &calendar)` finds clock times (`5pm` is 17:00:00). Every `Verdict` has `.value` and `.reasons`; a `Reason` has `rule` (a stable id such as `value.quantity`), `span` and `note`. Dates such as `3 March 2027` are found by `parse_dates` too.

`convert` is exact when the result has a finite decimal expansion (`30 cm` is `0.3 m`); when it does not (`1 m` in `ft` is `3.2808398950131233595800524934`) the division is rounded to 28 decimal places, the most `Decimal` holds. `convert` returns `Result<_, ConvertError>` and `UnitTable::from_pack` returns `Result<_, ValueError>`; both errors implement `std::error::Error`, so `?` works on them in a function that returns `Result<(), Box<dyn std::error::Error>>`, as `main` does in the example below. The unit ids in `packs/en/units`, with their dimension, factor to the base unit and offset (`base = value * factor + offset`), are:

<!-- units-table:start -->
| unit id | dimension | factor | offset |
|---|---|---|---|
| `mm` | length | 0.001 | 0 |
| `cm` | length | 0.01 | 0 |
| `m` | length | 1 | 0 |
| `km` | length | 1000 | 0 |
| `in` | length | 0.0254 | 0 |
| `ft` | length | 0.3048 | 0 |
| `yd` | length | 0.9144 | 0 |
| `mi` | length | 1609.344 | 0 |
| `mg` | mass | 0.000001 | 0 |
| `g` | mass | 0.001 | 0 |
| `kg` | mass | 1 | 0 |
| `oz` | mass | 0.028349523125 | 0 |
| `lb` | mass | 0.45359237 | 0 |
| `ml` | volume | 0.001 | 0 |
| `l` | volume | 1 | 0 |
| `s` | time | 1 | 0 |
| `min` | time | 60 | 0 |
| `h` | time | 3600 | 0 |
| `day` | time | 86400 | 0 |
| `week` | time | 604800 | 0 |
| `percent` | ratio | 0.01 | 0 |
| `B` | data | 1 | 0 |
| `KB` | data | 1000 | 0 |
| `MB` | data | 1000000 | 0 |
| `GB` | data | 1000000000 | 0 |
| `F` | temperature | 1 | 0 |
| `C` | temperature | 1.8 | 32 |
| `K` | temperature | 1.8 | -459.67 |
<!-- units-table:end -->

```rust
use semanticant_pack::Pack;
use semanticant_value::{CalendarRules, NumberRules, UnitTable, convert, parse_quantities, parse_times};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    # std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))?;
    let numbers = NumberRules::from_pack(&Pack::open(Path::new("packs/en/number-words"))?, '.', &[','])?;
    let calendar = CalendarRules::from_pack(&Pack::open(Path::new("packs/en/calendar"))?)?;
    let units = UnitTable::from_pack(&Pack::open(Path::new("packs/en/units"))?)?;
    let text = "Meet at 5pm; the box is 30 cm wide and weighs twelve kilograms.";

    for q in parse_quantities(text, &numbers, &units) {
        let quantity = &q.value.value;
        let base = if quantity.unit == "cm" { "m" } else { "kg" };
        let converted = convert(quantity, base, &units)?;
        // Prints `30 cm = 0.3 m` and `12 kg = 12 kg`; `q.reasons[0].rule` is "value.quantity".
        println!("{} {} = {} {} ({})", quantity.value, quantity.unit, converted.value, base, q.reasons[0].rule);
    }
    for t in parse_times(text, &calendar) {
        println!("{:02}:{:02}", t.value.value.hour, t.value.value.minute); // 17:00
    }
    Ok(())
}
```

### Finding cues

Negation, modality and hedge cues need three more crates (`semanticant-text` splits the text into tokens, `semanticant-cues` finds the cues, `semanticant-core` has the `LangTag`); the cue lists come from the `packs/en/cues` pack. A language tag is always required and never defaulted. The `en/cues` pack is small and self-authored: 11 negation cues (`not`, `no`, `never`, `without`, `denies`, `denied`, `absence of`, `free of`, `ruled out`, `is absent` and the phrase `no evidence of`; a cue can be several words), 5 modality cues (`may`, `might`, `could`, `must`, `should`) and 7 hedges (`possibly`, `probably`, `perhaps`, `suggests`, `appears to`, `seems`, `likely`); a word that is not in it, such as `cannot` or `certainly`, is not found. Add rows to `cues.tsv` (format: `crates/semanticant-cues/RULES.md`) to extend it. Cues are matched case-insensitively and come back in the order they appear in the text. Each row of `cues.tsv` gives a cue its own direction and window (the exact numbers are in that file, e.g. `perhaps` 3, `no` 4, `suggests` 5; punctuation tokens count towards the window): most cues are `forward` (the scope is the tokens after the cue, never including the cue), `ruled out` and `is absent` are `backward` (the tokens before it), and the window is the most tokens a scope can hold (3 to 5 in this pack). A scope also stops before a terminator word (`but`, `however`, `although`, `though`, `yet`, `except`, from `terminators.tsv`) or at a sentence-end token (by default `.` `!` `?` `;` `。` `！` `？`, changeable with an `ends.tsv` in the pack), and the end token itself is left out, so `"be unwell."` gives the scope `be unwell`. Other punctuation, such as a comma, stays inside the scope (`fine,`), and a scope may contain another cue. `cue.scope` is `None` for a cue with no direction or an empty scope (e.g. a cue right before the sentence end). The pack path below is relative to the repository root, so run the program from there or use an absolute path.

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
        // Prints three lines, one each for `not`, `probably` and `never`, e.g. `Hedge cue="probably" scope="fine,"`.
        // `v.reasons` says why a scope ended where it did.
        println!("{:?} cue={:?} scope={:?}", cue.kind, &text[cue.span.start()..cue.span.end()], scope);
    }
    Ok(())
}
```

### Splitting sentences and folding case

This needs `semanticant-text` and `semanticant-core` in your `Cargo.toml`. `semanticant-text` needs a `LangTag` for segmentation. Abbreviations come from the caller (no pack ships one): pass them without the trailing dot, so `Dr`, not `Dr.`. `fold` returns a `String` with full case folding (`ß` becomes `ss`) and takes no language. Sentence spans exclude the whitespace between sentences; the folded text keeps it.

```rust
use semanticant_core::LangTag;
use semanticant_text::{AbbreviationSet, FoldRules, Segmenter, UaxSegmenter, fold};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = "Dr. Smith met Mr. Jones.  He said STRASSE is spelled Straße!";
    let lang = LangTag::parse("en")?;
    let segmenter = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["Dr", "Mr"]));
    for s in segmenter.sentences(text, &lang) {
        // Each sentence is a `Verdict<Span>`: the span is `s.value`, the reasons say why it ended there.
        println!("{:?}", &text[s.value.start()..s.value.end()]);
    }
    let rules = FoldRules::new();
    assert_eq!(fold("STRASSE", &rules), fold("Straße", &rules));
    Ok(())
}
```

### Comparing strings and looking up senses

`semanticant-lexicon` needs `semanticant-lexicon`, `semanticant-pack` and `semanticant-core` in your `Cargo.toml`. String measures are plain values: `Levenshtein.score(a, b)` (also `JaroWinkler`, `Dice`, `DamerauLevenshtein`) returns a `Verdict<f64>`, a score in `[0, 1]` in `.value` with the reasons in `.reasons`. A sense inventory is read from a `kind = "lexicon"` pack (formats: `crates/semanticant-lexicon/RULES.md`); no lexicon pack ships in `packs/`, so the example builds one in memory with `Pack::from_parts` (`sha256_hex` computes the checksums the manifest needs). In `relations.tsv`, `dog<TAB>hypernym<TAB>animal` reads "animal is a hypernym of dog" (dog is a kind of animal), and the inverse `hyponym` row is added for you. `SenseId` is opaque; use `lemmas` and `gloss` to read a sense.

```rust
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance};
use semanticant_lexicon::{InMemoryInventory, JaroWinkler, Levenshtein, Measure, Relation, SenseInventory};
use semanticant_pack::{Pack, sha256_hex};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let senses = "animal\ten\tanimal\ta living creature\ndog\ten\tdog|domestic dog\t\ncat\ten\tcat\t\n";
    let relations = "dog\thypernym\tanimal\ncat\thypernym\tanimal\n";
    let en = LangTag::parse("en")?;
    let files = [("senses.tsv", senses), ("relations.tsv", relations)];
    let manifest = Manifest {
        name: "animals".into(),
        version: "1".into(),
        kind: "lexicon".into(),
        schema: SCHEMA_VERSION,
        lang: Some(en.clone()),
        provenance: Provenance {
            source: "written for this example".into(),
            licence: "MIT OR Apache-2.0".into(),
            credit: "SemanticAnt authors".into(),
            url: None,
            retrieved: None,
        },
        files: files
            .iter()
            .map(|(name, text)| {
                Ok(FileEntry { name: (*name).into(), sha256: Sha256Hex::parse(&sha256_hex(text.as_bytes()))? })
            })
            .collect::<Result<_, semanticant_core::CoreError>>()?,
    };
    let data: HashMap<String, Vec<u8>> =
        files.iter().map(|(name, text)| ((*name).to_string(), text.as_bytes().to_vec())).collect();
    let inventory = InMemoryInventory::from_pack(&Pack::from_parts(manifest, data)?)?;

    let dog = inventory.senses("dog", &en)[0];
    println!("{:?}", inventory.lemmas(dog)); // ["dog", "domestic dog"]
    for parent in inventory.relations(dog, &Relation::Hypernym) {
        println!("kind of {:?}", inventory.lemmas(parent)); // kind of ["animal"]
    }
    for v in [Levenshtein.score("kitten", "sitting"), JaroWinkler.score("kitten", "sitting")] {
        println!("{:.3} {}", v.value, v.reasons[0].note);
    }
    Ok(())
}
```

### Reading a pack

A pack is a directory with `pack.toml` and the data files it lists (format: `crates/semanticant-pack/README.md`). `Pack::open` verifies every file's SHA-256 before it hands out any bytes: `manifest()` has the name, kind, version, provenance and `files` (the `name` of each listed file, e.g. `units.tsv`; `packs/en/number-words` lists `words.tsv`), `file(name)` gives a listed file's bytes as an `Option<&[u8]>` (`None` for an unlisted name), `text(name)` the same as UTF-8, and `tsv(name)` (an `Option`; use it on `.tsv` files) the data rows of a tab-separated file as a `Vec<Vec<&str>>` (comment lines starting with `#` and blank lines are skipped). `Pack::from_parts(manifest, files)` (files: a `HashMap<String, Vec<u8>>` that must hold every file the manifest lists, so a pack with several files needs all of them; a missing file is an error too, reported as `listed file is missing: <name>`) builds a pack in memory with the same checks and returns an `Err` for a bad one, which is how you see what a damaged pack reports. This example needs only `semanticant-pack` in your `Cargo.toml`.

```rust
use semanticant_pack::Pack;
use std::collections::HashMap;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    # std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))?;
    let pack = Pack::open(Path::new("packs/en/units"))?;
    let m = pack.manifest();
    println!("{} {} ({})", m.name, m.version, m.provenance.licence);
    for row in pack.tsv("units.tsv").expect("listed file").iter().take(3) {
        println!("{row:?}"); // units.tsv: surface, unit id, dimension, factor
    }
    // The same manifest with one byte of units.tsv changed is refused (units has one file; the other packs list several, e.g. en/calendar has months.tsv, ordinals.tsv and meridiem.tsv).
    let mut bytes = pack.file("units.tsv").expect("listed file").to_vec();
    bytes[0] ^= 1;
    let damaged = Pack::from_parts(m.clone(), HashMap::from([("units.tsv".to_string(), bytes)]));
    // Prints: checksum mismatch for units.tsv: manifest says <sha256>, file is <sha256>
    println!("{}", damaged.err().expect("a changed file is refused"));
    Ok(())
}
```

Next: `crates/semanticant-value/README.md` lists what `-value` reads and does not read, and `crates/semanticant-value/RULES.md` has the pack file formats and the stable reason ids. Units, quantities and times are `parse_quantities`, `convert` and `parse_times` in the same crate. Every result is a `Verdict` carrying its `Reason`s.

Part of the field-library layer of the AnalysAnt family: these libraries are toolsets that AnalysAnt's lenses (and other projects, such as
SageAnt) use as dependencies. The standing rule (CireSnave, 2026-11-18): if a project needs a tool that falls in this field, the tool is
built here and used as a dependency by the project that needs it.

Licence: MIT OR Apache-2.0.
