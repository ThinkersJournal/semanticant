#![allow(missing_docs)]
//! Claims the root README makes in prose and in code-block comments (docs/README-CLAIMS-root.md).
//! The README's code blocks run as doctests but assert almost nothing; these tests assert what the prose says.
use semanticant_core::LangTag;
use semanticant_cues::{CueKind, CueRules, find_cues};
use semanticant_pack::Pack;
use semanticant_text::{AbbreviationSet, FoldRules, Segmenter, UaxSegmenter, fold};
use semanticant_value::{
    CalendarRules, NumberRules, UnitTable, convert, parse_dates, parse_numbers, parse_quantities,
    parse_times,
};
use std::path::{Path, PathBuf};

fn root(p: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(p)
}
fn pack(p: &str) -> Pack {
    Pack::open(&root(p)).unwrap_or_else(|e| panic!("{p}: {e}"))
}
fn rows(p: &str, file: &str) -> Vec<Vec<String>> {
    pack(p)
        .tsv(file)
        .unwrap()
        .iter()
        .map(|r| r.iter().map(|c| c.to_string()).collect())
        .collect()
}

/// README: the date parser reports 2026-03-03 (with "3rd" read as part of the date); the number parser reports
/// 21 from "twenty-one" and also the 2026 inside the date.
#[test]
fn the_quickstart_sentence_gives_the_dates_and_numbers_the_readme_names() {
    let text = "Meet me on March 3rd, 2026, bring twenty-one chairs.";
    let numbers = NumberRules::from_pack(&pack("packs/en/number-words"), '.', &[',']).unwrap();
    let calendar = CalendarRules::from_pack(&pack("packs/en/calendar")).unwrap();
    let dates = parse_dates(text, &calendar);
    assert_eq!(dates.len(), 1);
    let r = &dates[0].readings[0].value;
    assert_eq!((r.year, r.month, r.day), (Some(2026), Some(3), Some(3)));
    assert_eq!(
        &text[dates[0].span.start()..dates[0].span.end()],
        "March 3rd, 2026"
    );
    let ns = parse_numbers(text, &numbers);
    let vals: Vec<String> = ns.iter().map(|n| n.value.value.to_string()).collect();
    assert!(vals.contains(&"21".to_string()), "{vals:?}");
    let inside = ns
        .iter()
        .find(|n| n.value.value.to_string() == "2026")
        .expect("the 2026 inside the date");
    assert!(
        inside.value.span.start() >= dates[0].span.start()
            && inside.value.span.end() <= dates[0].span.end()
    );
}

/// README: "Prints `30 cm = 0.3 m` and `12 kg = 12 kg`; `q.reasons[0].rule` is "value.quantity"" and times print 17:00.
#[test]
fn the_quantities_example_prints_what_its_comment_says() {
    let numbers = NumberRules::from_pack(&pack("packs/en/number-words"), '.', &[',']).unwrap();
    let calendar = CalendarRules::from_pack(&pack("packs/en/calendar")).unwrap();
    let units = UnitTable::from_pack(&pack("packs/en/units")).unwrap();
    let text = "Meet at 5pm; the box is 30 cm wide and weighs twelve kilograms.";
    let mut lines = Vec::new();
    for q in parse_quantities(text, &numbers, &units) {
        let quantity = &q.value.value;
        let base = if quantity.unit == "cm" { "m" } else { "kg" };
        let converted = convert(quantity, base, &units).unwrap();
        assert_eq!(q.reasons[0].rule, "value.quantity");
        lines.push(format!(
            "{} {} = {} {}",
            quantity.value, quantity.unit, converted.value, base
        ));
    }
    assert_eq!(lines, vec!["30 cm = 0.3 m", "12 kg = 12 kg"]);
    let t = parse_times(text, &calendar);
    assert_eq!(t.len(), 1);
    assert_eq!((t[0].value.value.hour, t[0].value.value.minute), (17, 0));
}

/// README: the base unit ids in `packs/en/units` are m, kg, s, l, F and B.
#[test]
fn the_base_unit_ids_are_the_six_the_readme_lists() {
    let mut bases: Vec<String> = rows("packs/en/units", "units.tsv")
        .into_iter()
        .filter(|r| r[3] == "1" && r.get(4).is_none_or(|o| o == "0"))
        .map(|r| format!("{} {}", r[1], r[2]))
        .collect();
    bases.sort();
    bases.dedup();
    assert_eq!(
        bases,
        vec![
            "B data",
            "F temperature",
            "kg mass",
            "l volume",
            "m length",
            "s time"
        ]
    );
}

/// README "Finding cues": the en/cues pack has 11 negation, 5 modality and 7 hedge cues, with the words listed.
#[test]
fn the_en_cue_pack_has_the_cues_the_readme_lists() {
    let r = rows("packs/en/cues", "cues.tsv");
    let of = |k: &str| -> Vec<&str> {
        r.iter()
            .filter(|x| x[1] == k)
            .map(|x| x[0].as_str())
            .collect()
    };
    assert_eq!(
        of("negation"),
        [
            "not",
            "no",
            "never",
            "without",
            "no evidence of",
            "denies",
            "denied",
            "absence of",
            "free of",
            "ruled out",
            "is absent"
        ]
    );
    assert_eq!(of("modality"), ["may", "might", "could", "must", "should"]);
    assert_eq!(
        of("hedge"),
        [
            "possibly",
            "probably",
            "perhaps",
            "suggests",
            "appears to",
            "seems",
            "likely"
        ]
    );
    let no = |p: &str| !r.iter().any(|x| x[0] == p);
    assert!(
        no("cannot") && no("certainly"),
        "README: a word not in the pack, such as cannot or certainly, is not found"
    );
}

/// README: windows ("perhaps" 3, "no" 4, "suggests" 5; 3 to 5 in this pack); only "ruled out" and "is absent" are backward.
#[test]
fn cue_windows_and_directions_are_as_the_readme_says() {
    let r = rows("packs/en/cues", "cues.tsv");
    let win = |p: &str| {
        r.iter().find(|x| x[0] == p).unwrap()[3]
            .parse::<usize>()
            .unwrap()
    };
    assert_eq!((win("perhaps"), win("no"), win("suggests")), (3, 4, 5));
    assert!(
        r.iter()
            .all(|x| (3..=5).contains(&x[3].parse::<usize>().unwrap()))
    );
    let back: Vec<&str> = r
        .iter()
        .filter(|x| x[2] == "backward")
        .map(|x| x[0].as_str())
        .collect();
    assert_eq!(back, ["ruled out", "is absent"]);
    assert!(
        r.iter()
            .filter(|x| x[2] != "backward")
            .all(|x| x[2] == "forward")
    );
}

/// README: terminators are but, however, although, though, yet, except.
#[test]
fn the_terminators_are_the_six_the_readme_lists() {
    let t: Vec<String> = rows("packs/en/cues", "terminators.tsv")
        .into_iter()
        .map(|r| r[0].clone())
        .collect();
    assert_eq!(t, ["but", "however", "although", "though", "yet", "except"]);
}

fn cues_of(text: &str) -> Vec<(CueKind, String, Option<String>)> {
    let rules = CueRules::from_pack(&pack("packs/en/cues")).unwrap();
    let tokens = UaxSegmenter::default().tokens(text, &LangTag::parse("en").unwrap());
    find_cues(&tokens, &rules)
        .iter()
        .map(|v| {
            let c = &v.value;
            (
                c.kind.clone(),
                text[c.span.start()..c.span.end()].to_string(),
                c.scope.map(|s| text[s.start()..s.end()].to_string()),
            )
        })
        .collect()
}

/// README: the cue example "prints three lines, one each for `not`, `probably` and `never`, e.g. `Hedge cue="probably" scope="fine,"`".
#[test]
fn the_cue_example_finds_not_probably_and_never_with_the_scope_the_comment_shows() {
    let r = cues_of("I do not think this is probably fine, but it never failed.");
    let cues: Vec<&str> = r.iter().map(|x| x.1.as_str()).collect();
    assert_eq!(cues, ["not", "probably", "never"]);
    let p = r.iter().find(|x| x.1 == "probably").unwrap();
    assert_eq!((p.0, p.2.as_deref()), (CueKind::Hedge, Some("fine,")));
}

/// README: "the end token itself is left out, so `"be unwell."` gives the scope `be unwell`"; "a comma stays inside the
/// scope"; "a cue with no direction or an empty scope (a cue right before the sentence end) has scope None"; matching is
/// case-insensitive and in text order.
#[test]
fn scope_edges_follow_the_readme() {
    let r = cues_of("She MAY be unwell.");
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].1.as_str(), r[0].2.as_deref()),
        ("MAY", Some("be unwell"))
    );
    let end = cues_of("Nothing was seen without.");
    assert_eq!(end[0].2, None);
}

/// README "Splitting sentences": abbreviations without the dot; spans exclude the whitespace between sentences; `fold`
/// turns `ß` into `ss`.
#[test]
fn the_sentence_example_splits_after_the_unlisted_period_only() {
    let text = "Dr. Smith met Mr. Jones.  He said STRASSE is spelled Straße!";
    let lang = LangTag::parse("en").unwrap();
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["Dr", "Mr"]));
    let s: Vec<&str> = seg
        .sentences(text, &lang)
        .iter()
        .map(|v| &text[v.value.start()..v.value.end()])
        .collect();
    assert_eq!(
        s,
        [
            "Dr. Smith met Mr. Jones.",
            "He said STRASSE is spelled Straße!"
        ]
    );
    let rules = FoldRules::new();
    assert_eq!(fold("Straße", &rules), "strasse");
    assert_eq!(fold("STRASSE", &rules), fold("Straße", &rules));
}

/// README: the crate table and the "Design and decisions" and "data packs" links point at files that exist.
#[test]
fn the_files_the_readme_links_to_exist() {
    let readme = std::fs::read_to_string(root("README.md")).unwrap();
    for p in [
        "crates/semanticant-core/README.md",
        "crates/semanticant-text/README.md",
        "crates/semanticant-pack/README.md",
        "crates/semanticant-lexicon/README.md",
        "crates/semanticant-value/README.md",
        "crates/semanticant-cues/README.md",
        "docs/SPEC-STEP1.md",
        "CHANGELOG.md",
        "packs/README.md",
        "crates/semanticant-cues/RULES.md",
        "crates/semanticant-lexicon/RULES.md",
        "crates/semanticant-value/RULES.md",
    ] {
        assert!(readme.contains(p), "the README no longer mentions {p}");
        assert!(root(p).exists(), "{p} does not exist");
    }
}

/// README: "You can build a quantity by hand as `Quantity { value: Decimal::from(5), unit: "kg".to_string() }`."
#[test]
fn a_quantity_can_be_built_by_hand_and_converted() {
    use semanticant_value::{Decimal, Quantity};
    let units = UnitTable::from_pack(&pack("packs/en/units")).unwrap();
    let q = Quantity {
        value: Decimal::from(5),
        unit: "kg".to_string(),
    };
    assert_eq!(convert(&q, "g", &units).unwrap().value.to_string(), "5000");
}

/// README: "Dates such as `3 March 2027` are found by `parse_dates` too."
#[test]
fn a_day_first_textual_date_is_found() {
    let calendar = CalendarRules::from_pack(&pack("packs/en/calendar")).unwrap();
    let d = parse_dates("on 3 March 2027 we met", &calendar);
    assert_eq!(d.len(), 1);
    let r = &d[0].readings[0].value;
    assert_eq!((r.year, r.month, r.day), (Some(2027), Some(3), Some(3)));
}

/// README: "punctuation tokens count towards the window" and "other punctuation, such as a comma, stays inside the scope".
#[test]
fn punctuation_counts_towards_the_window_and_a_comma_stays_in_the_scope() {
    use semanticant_cues::{CueKind, CueRules, Direction};
    let rules = CueRules::new().with_cue("no", CueKind::Negation, Direction::Forward, 2, 1.0);
    let text = "no, a b c";
    let tokens = UaxSegmenter::default().tokens(text, &LangTag::parse("en").unwrap());
    let v = find_cues(&tokens, &rules);
    let s = v[0].value.scope.unwrap();
    assert_eq!(&text[s.start()..s.end()], ", a");
}

/// README: "`fold` ... takes no language"; "the folded text keeps" the whitespace between sentences.
#[test]
fn fold_keeps_whitespace_and_needs_no_language() {
    assert_eq!(fold("A  B\tC", &FoldRules::new()), "a  b\tc");
}

/// README: "no lexicon pack ships in `packs/`".
#[test]
fn no_pack_under_packs_has_kind_lexicon() {
    let mut seen = 0;
    for lang in std::fs::read_dir(root("packs")).unwrap() {
        let lang = lang.unwrap().path();
        if !lang.is_dir() {
            continue;
        }
        for p in std::fs::read_dir(&lang).unwrap() {
            let p = p.unwrap().path();
            if p.join("pack.toml").exists() {
                seen += 1;
                let pk = Pack::open(&p).unwrap();
                assert_ne!(pk.manifest().kind, "lexicon", "{}", p.display());
            }
        }
    }
    assert!(seen >= 8, "the scan found {seen} packs; it is broken");
}

/// README: "`packs/en/number-words` lists `words.tsv`".
#[test]
fn the_number_words_pack_lists_words_tsv() {
    let names: Vec<String> = pack("packs/en/number-words")
        .manifest()
        .files
        .iter()
        .map(|f| f.name.clone())
        .collect();
    assert_eq!(names, ["words.tsv"]);
}
