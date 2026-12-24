#![allow(missing_docs)]
//! Public-API tests for semanticant-core. Error paths first, then documented behaviour.
use semanticant_core::pack::{
    FileEntry, MANIFEST_FILE, Manifest, PackKind, SCHEMA_VERSION, Sha256Hex,
};
use semanticant_core::*;
use std::collections::HashSet;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn prov() -> Provenance {
    Provenance {
        source: "Example Wordnet".into(),
        licence: "MIT OR Apache-2.0".into(),
        credit: "Example authors".into(),
        url: None,
        retrieved: Some("2026-11-18".into()),
    }
}

fn manifest() -> Manifest {
    Manifest {
        name: "demo".into(),
        version: "1.0.0".into(),
        kind: "lexicon".into(),
        schema: SCHEMA_VERSION,
        lang: Some(LangTag::parse("en").unwrap()),
        provenance: prov(),
        files: vec![FileEntry {
            name: "data/senses.jsonl".into(),
            sha256: Sha256Hex::parse(H).unwrap(),
        }],
    }
}

fn sp(a: usize, b: usize) -> Span {
    Span::new(a, b).unwrap()
}

// ---------------------------------------------------------------- error paths

#[test]
fn span_new_rejects_start_after_end_by_one() {
    assert_eq!(
        Span::new(1, 0),
        Err(CoreError::InvalidSpan { start: 1, end: 0 })
    );
}

#[test]
fn span_new_rejects_max_start_with_zero_end() {
    assert_eq!(
        Span::new(usize::MAX, 0),
        Err(CoreError::InvalidSpan {
            start: usize::MAX,
            end: 0
        })
    );
}

#[test]
fn span_new_accepts_equal_bounds_as_empty() {
    let s = Span::new(7, 7).unwrap();
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
}

#[test]
fn span_slice_out_of_range_end_is_none() {
    assert_eq!(sp(0, 4).slice("abc"), None);
}

#[test]
fn span_slice_start_past_text_is_none() {
    assert_eq!(sp(4, 4).slice("abc"), None);
}

#[test]
fn span_slice_inside_multibyte_char_is_none() {
    // 'é' is two bytes: offsets 0 and 2 are boundaries, 1 is not.
    assert_eq!(sp(1, 2).slice("é"), None);
    assert_eq!(sp(0, 2).slice("é"), Some("é"));
}

#[test]
fn langtag_rejects_empty_and_single_letter() {
    assert_eq!(
        LangTag::parse(""),
        Err(CoreError::InvalidLangTag(String::new()))
    );
    assert_eq!(
        LangTag::parse("e"),
        Err(CoreError::InvalidLangTag("e".to_string()))
    );
}

#[test]
fn langtag_rejects_four_letter_primary_language() {
    // lengths 2..=3 and 5..=8 are allowed; 4 and 9 are not
    assert!(LangTag::parse("abcd").is_err());
    assert!(LangTag::parse("abcdefghi").is_err());
}

#[test]
fn langtag_rejects_digits_in_primary_language() {
    assert!(LangTag::parse("e1").is_err());
    assert!(LangTag::parse("123").is_err());
}

#[test]
fn langtag_rejects_underscore_separator_with_input_in_error() {
    assert_eq!(
        LangTag::parse("en_GB"),
        Err(CoreError::InvalidLangTag("en_GB".to_string()))
    );
}

#[test]
fn langtag_rejects_empty_subtags() {
    assert!(LangTag::parse("en-").is_err());
    assert!(LangTag::parse("-en").is_err());
    assert!(LangTag::parse("en--GB").is_err());
}

#[test]
fn langtag_rejects_nine_char_subtag_but_accepts_eight() {
    assert!(LangTag::parse("en-123456789").is_err());
    assert_eq!(
        LangTag::parse("en-12345678").unwrap().as_str(),
        "en-12345678"
    );
}

#[test]
fn langtag_rejects_non_ascii() {
    assert!(LangTag::parse("ünï").is_err());
    assert!(LangTag::parse("en-é").is_err());
}

#[test]
fn langtag_from_str_error_matches_parse() {
    assert_eq!(
        "en_GB".parse::<LangTag>(),
        Err(CoreError::InvalidLangTag("en_GB".to_string()))
    );
}

#[test]
fn sha256_rejects_uppercase_with_input_in_error() {
    let up = H.to_uppercase();
    assert_eq!(
        Sha256Hex::parse(&up),
        Err(CoreError::InvalidChecksum(up.clone()))
    );
}

#[test]
fn sha256_rejects_length_63_and_65_and_empty() {
    assert!(Sha256Hex::parse(&H[..63]).is_err());
    assert!(Sha256Hex::parse(&format!("{H}a")).is_err());
    assert_eq!(
        Sha256Hex::parse(""),
        Err(CoreError::InvalidChecksum(String::new()))
    );
}

#[test]
fn sha256_rejects_non_hex_letter_at_boundary() {
    // 'g' is the first letter after 'f'; '`' is the byte before 'a'
    let g = format!("g{}", &H[1..]);
    assert!(Sha256Hex::parse(&g).is_err());
    let tick = format!("`{}", &H[1..]);
    assert!(Sha256Hex::parse(&tick).is_err());
}

#[test]
fn provenance_empty_source_is_reported_before_other_empties() {
    let mut p = prov();
    p.source = "  ".into();
    p.credit = String::new();
    p.licence = String::new();
    assert_eq!(p.validate(), Err(CoreError::EmptyField("source")));
}

#[test]
fn provenance_empty_credit_is_reported_before_empty_licence() {
    let mut p = prov();
    p.credit = "\t".into();
    p.licence = String::new();
    assert_eq!(p.validate(), Err(CoreError::EmptyField("credit")));
}

#[test]
fn provenance_blank_licence_is_empty_field_not_invalid_licence() {
    let mut p = prov();
    p.licence = "   ".into();
    assert_eq!(p.validate(), Err(CoreError::EmptyField("licence")));
}

#[test]
fn provenance_malformed_licences_carry_input_text() {
    for bad in [
        "OR MIT",
        "MIT OR",
        "MIT WITH",
        "MIT AND AND Apache-2.0",
        "(MIT",
        "MIT)",
        ")MIT(",
        "MIT Apache-2.0",
        "M!T",
        "()",
        "(MIT OR () Apache-2.0)",
        "(MIT OR)",
        "MIT OR (",
        "MIT()",
        "AND",
        "mit or apache-2.0",
    ] {
        let mut p = prov();
        p.licence = bad.into();
        assert_eq!(
            p.validate(),
            Err(CoreError::InvalidLicence(bad.to_string())),
            "{bad}"
        );
    }
}

#[test]
fn provenance_bad_dates_carry_input_text() {
    for bad in [
        "",
        "2026-13-01",
        "2026-00-10",
        "2026-01-00",
        "2026-11-32",
        "26-11-18",
        "2026/11/18",
        "2026-11-1a",
        "2026-11-188",
        " 2026-11-18",
        "+026-11-18",
    ] {
        let mut p = prov();
        p.retrieved = Some(bad.into());
        assert_eq!(
            p.validate(),
            Err(CoreError::InvalidDate(bad.to_string())),
            "{bad:?}"
        );
    }
}

#[test]
fn manifest_wrong_schema_zero_and_two_are_unsupported() {
    for v in [0u32, 2, u32::MAX] {
        let mut m = manifest();
        m.schema = v;
        assert_eq!(m.validate(), Err(CoreError::UnsupportedSchema(v)));
    }
}

#[test]
fn manifest_schema_is_checked_before_empty_fields() {
    let mut m = manifest();
    m.schema = 5;
    m.name = String::new();
    assert_eq!(m.validate(), Err(CoreError::UnsupportedSchema(5)));
}

#[test]
fn manifest_empty_name_version_kind_are_reported_in_that_order() {
    let mut m = manifest();
    m.name = " ".into();
    m.version = String::new();
    m.kind = String::new();
    assert_eq!(m.validate(), Err(CoreError::EmptyField("name")));
    m.name = "demo".into();
    assert_eq!(m.validate(), Err(CoreError::EmptyField("version")));
    m.version = "1".into();
    assert_eq!(m.validate(), Err(CoreError::EmptyField("kind")));
}

#[test]
fn manifest_empty_fields_are_checked_before_provenance() {
    let mut m = manifest();
    m.kind = String::new();
    m.provenance.source = String::new();
    assert_eq!(m.validate(), Err(CoreError::EmptyField("kind")));
}

#[test]
fn manifest_provenance_error_is_reported_before_empty_files() {
    let mut m = manifest();
    m.provenance.licence = "M!T".into();
    m.files.clear();
    assert_eq!(
        m.validate(),
        Err(CoreError::InvalidLicence("M!T".to_string()))
    );
}

#[test]
fn manifest_empty_files_list_is_refused() {
    let mut m = manifest();
    m.files.clear();
    assert_eq!(m.validate(), Err(CoreError::EmptyField("files")));
}

#[test]
fn manifest_duplicate_file_names_the_duplicate() {
    let mut m = manifest();
    m.files.push(FileEntry {
        name: "other.tsv".into(),
        sha256: Sha256Hex::parse(H).unwrap(),
    });
    m.files.push(FileEntry {
        name: "data/senses.jsonl".into(),
        sha256: Sha256Hex::parse(&"a".repeat(64)).unwrap(),
    });
    assert_eq!(
        m.validate(),
        Err(CoreError::DuplicateFile("data/senses.jsonl".to_string()))
    );
}

#[test]
fn manifest_bad_file_names_are_refused_with_the_name() {
    for bad in [
        "", "/abs", "../x", "a/../b", "a/..", "a//b", "./a", "a/./b", "a/", r"a\b", "C:/x", "a:b",
        "a\0b",
    ] {
        let mut m = manifest();
        m.files[0].name = bad.into();
        assert_eq!(
            m.validate(),
            Err(CoreError::InvalidFileName(bad.to_string())),
            "{bad:?}"
        );
    }
}

#[test]
fn manifest_bad_name_in_second_file_is_found() {
    let mut m = manifest();
    m.files.push(FileEntry {
        name: "../evil".into(),
        sha256: Sha256Hex::parse(H).unwrap(),
    });
    assert_eq!(
        m.validate(),
        Err(CoreError::InvalidFileName("../evil".to_string()))
    );
}

// ------------------------------------------------------- error Display text

#[test]
fn display_invalid_span() {
    assert_eq!(
        CoreError::InvalidSpan { start: 3, end: 2 }.to_string(),
        "invalid span: start 3 > end 2"
    );
}

#[test]
fn display_invalid_lang_tag() {
    assert_eq!(
        CoreError::InvalidLangTag("x_y".into()).to_string(),
        "invalid language tag: \"x_y\""
    );
}

#[test]
fn display_empty_field() {
    assert_eq!(
        CoreError::EmptyField("files").to_string(),
        "required field is empty: files"
    );
}

#[test]
fn display_invalid_licence() {
    assert_eq!(
        CoreError::InvalidLicence("M!T".into()).to_string(),
        "invalid licence expression: \"M!T\""
    );
}

#[test]
fn display_invalid_date() {
    assert_eq!(
        CoreError::InvalidDate("2026-13-01".into()).to_string(),
        "invalid date (want YYYY-MM-DD): \"2026-13-01\""
    );
}

#[test]
fn display_invalid_checksum() {
    assert_eq!(
        CoreError::InvalidChecksum("abc".into()).to_string(),
        "invalid checksum (want 64 lowercase hex): \"abc\""
    );
}

#[test]
fn display_invalid_file_name() {
    assert_eq!(
        CoreError::InvalidFileName("../x".into()).to_string(),
        "invalid pack file name: \"../x\""
    );
}

#[test]
fn display_duplicate_file() {
    assert_eq!(
        CoreError::DuplicateFile("a.tsv".into()).to_string(),
        "duplicate pack file: \"a.tsv\""
    );
}

#[test]
fn display_unsupported_schema() {
    assert_eq!(
        CoreError::UnsupportedSchema(7).to_string(),
        "unsupported pack schema version: 7"
    );
}

#[test]
fn core_error_is_std_error_clone_and_eq() {
    let e = CoreError::EmptyField("name");
    let boxed: Box<dyn std::error::Error> = Box::new(e.clone());
    assert!(boxed.source().is_none());
    assert_eq!(boxed.to_string(), "required field is empty: name");
    assert_eq!(e.clone(), e);
    assert_ne!(e, CoreError::EmptyField("kind"));
}

// ------------------------------------------------------------ documented behaviour

#[test]
fn span_accessors_report_bounds_and_length() {
    let s = sp(2, 9);
    assert_eq!(s.start(), 2);
    assert_eq!(s.end(), 9);
    assert_eq!(s.len(), 7);
    assert!(!s.is_empty());
}

#[test]
fn span_slice_returns_quoted_text() {
    assert_eq!(sp(1, 4).slice("abcdef"), Some("bcd"));
    assert_eq!(sp(0, 6).slice("abcdef"), Some("abcdef"));
    assert_eq!(sp(3, 3).slice("abc"), Some(""));
}

#[test]
fn span_contains_includes_equal_and_edge_cases() {
    let a = sp(2, 6);
    assert!(a.contains(&a));
    assert!(a.contains(&sp(2, 4)));
    assert!(a.contains(&sp(4, 6)));
    assert!(!a.contains(&sp(1, 4)));
    assert!(!a.contains(&sp(4, 7)));
    assert!(a.contains(&sp(6, 6)), "empty span at end edge is inside");
    assert!(!a.contains(&sp(7, 7)));
}

#[test]
fn span_overlaps_is_half_open() {
    let a = sp(0, 5);
    assert!(a.overlaps(&sp(4, 9)), "one shared byte overlaps");
    assert!(!a.overlaps(&sp(5, 9)), "adjacent spans do not overlap");
    assert!(!sp(5, 9).overlaps(&a));
    assert!(a.overlaps(&a));
    assert!(a.overlaps(&sp(1, 2)));
    assert!(!a.overlaps(&sp(7, 8)));
    assert!(!sp(2, 2).overlaps(&sp(2, 2)), "empty spans share no byte");
}

#[test]
fn span_union_covers_both_inputs() {
    assert_eq!(sp(0, 5).union(&sp(5, 8)), sp(0, 8));
    assert_eq!(sp(5, 8).union(&sp(0, 5)), sp(0, 8));
    assert_eq!(sp(0, 2).union(&sp(10, 12)), sp(0, 12), "gap is covered");
    assert_eq!(sp(0, 9).union(&sp(2, 3)), sp(0, 9));
    assert_eq!(sp(4, 4).union(&sp(4, 4)), sp(4, 4));
}

#[test]
fn span_derives_copy_ord_and_hash() {
    let a = sp(1, 3);
    let b = a; // Copy
    assert_eq!(a, b);
    assert!(sp(1, 3) < sp(1, 4));
    assert!(sp(1, 9) < sp(2, 3));
    let mut set = HashSet::new();
    set.insert(a);
    set.insert(b);
    assert_eq!(set.len(), 1);
}

#[test]
fn langtag_undetermined_constant_is_und_and_parses() {
    assert_eq!(LangTag::UNDETERMINED, "und");
    assert_eq!(
        LangTag::parse(LangTag::UNDETERMINED).unwrap().as_str(),
        "und"
    );
}

#[test]
fn langtag_canonical_case_per_subtag_kind() {
    for (input, want) in [
        ("EN", "en"),
        ("en-gb", "en-GB"),
        ("ZH-hant-tw", "zh-Hant-TW"),
        ("sr-LATN", "sr-Latn"),
        ("en-latn", "en-Latn"),
        ("en-1234", "en-1234"),
        ("en-GB-OXENDICT", "en-GB-oxendict"),
        ("EN-us-X-Private", "en-US-x-private"),
        ("abcde", "abcde"),
        ("ABCDEFGH", "abcdefgh"),
        ("en-12", "en-12"),
        ("en-A1", "en-a1"),
    ] {
        assert_eq!(LangTag::parse(input).unwrap().as_str(), want, "{input}");
    }
}

#[test]
fn langtag_four_letter_subtag_is_title_case_only_in_first_position() {
    // second subtag position (i == 1) is not a script: lowercased
    assert_eq!(LangTag::parse("en-GB-latn").unwrap().as_str(), "en-GB-latn");
}

#[test]
fn langtag_language_is_primary_subtag() {
    assert_eq!(LangTag::parse("en-GB").unwrap().language(), "en");
    assert_eq!(LangTag::parse("zh-Hant-TW").unwrap().language(), "zh");
    assert_eq!(LangTag::parse("und").unwrap().language(), "und");
    assert_eq!(LangTag::parse("ABCDE").unwrap().language(), "abcde");
}

#[test]
fn langtag_display_matches_as_str() {
    let t = LangTag::parse("zh-hant-tw").unwrap();
    assert_eq!(t.to_string(), "zh-Hant-TW");
    assert_eq!(format!("{t}"), t.as_str());
}

#[test]
fn langtag_from_str_parses_and_canonicalises() {
    let t: LangTag = "FR-ca".parse().unwrap();
    assert_eq!(t.as_str(), "fr-CA");
    assert_eq!(t, LangTag::parse("fr-CA").unwrap());
}

#[test]
fn langtag_equal_after_canonicalisation_and_ordered_by_text() {
    assert_eq!(LangTag::parse("EN").unwrap(), LangTag::parse("en").unwrap());
    assert!(LangTag::parse("de").unwrap() < LangTag::parse("en").unwrap());
    let mut set = HashSet::new();
    set.insert(LangTag::parse("en-gb").unwrap());
    set.insert(LangTag::parse("EN-GB").unwrap());
    assert_eq!(set.len(), 1);
}

#[test]
fn pack_constants_have_documented_values() {
    assert_eq!(SCHEMA_VERSION, 1);
    assert_eq!(MANIFEST_FILE, "pack.toml");
}

#[test]
fn sha256_accepts_exactly_64_lowercase_hex_and_returns_text() {
    let d = Sha256Hex::parse(H).unwrap();
    assert_eq!(d.as_str(), H);
    assert_eq!(d.as_str().len(), 64);
    let zeros = "0".repeat(64);
    assert_eq!(Sha256Hex::parse(&zeros).unwrap().as_str(), zeros);
    let fs = "f".repeat(64);
    assert!(Sha256Hex::parse(&fs).is_ok());
    assert_eq!(
        Sha256Hex::parse(&fs).unwrap(),
        Sha256Hex::parse(&fs).unwrap()
    );
}

#[test]
fn file_entry_holds_name_and_checksum() {
    let e = FileEntry {
        name: "a/b.tsv".into(),
        sha256: Sha256Hex::parse(H).unwrap(),
    };
    assert_eq!(e.name, "a/b.tsv");
    assert_eq!(e.sha256.as_str(), H);
    assert_eq!(e.clone(), e);
}

#[test]
fn pack_kind_is_a_plain_string() {
    let k: PackKind = String::from("number-words");
    let mut m = manifest();
    m.kind = k;
    assert!(m.validate().is_ok());
}

#[test]
fn manifest_valid_baseline_and_optional_lang() {
    assert!(manifest().validate().is_ok());
    let mut m = manifest();
    m.lang = None;
    assert!(m.validate().is_ok());
}

#[test]
fn manifest_accepts_safe_file_names() {
    for ok in ["a", "a.b", "..a", "a..", "dir/sub/file.jsonl", "a b.tsv"] {
        let mut m = manifest();
        m.files[0].name = ok.into();
        assert_eq!(m.validate(), Ok(()), "{ok:?}");
    }
}

#[test]
fn manifest_same_checksum_different_names_is_not_duplicate() {
    let mut m = manifest();
    m.files.push(FileEntry {
        name: "second.tsv".into(),
        sha256: Sha256Hex::parse(H).unwrap(),
    });
    assert_eq!(m.validate(), Ok(()));
}

#[test]
fn provenance_valid_with_and_without_optional_fields() {
    assert_eq!(prov().validate(), Ok(()));
    let mut p = prov();
    p.retrieved = None;
    p.url = Some("https://example.org/data".into());
    assert_eq!(p.validate(), Ok(()));
    assert_eq!(p.url.as_deref(), Some("https://example.org/data"));
}

#[test]
fn provenance_accepts_well_formed_licences() {
    for ok in [
        "MIT",
        "CC-BY-SA-4.0",
        "MIT OR Apache-2.0",
        "(MIT OR Apache-2.0) AND Unicode-3.0",
        "Apache-2.0 WITH LLVM-exception",
        "GPL-2.0+",
        "((MIT))",
        "MIT AND (Apache-2.0)",
        "  MIT  ",
        "DocumentRef-x:LicenseRef-y",
    ] {
        let mut p = prov();
        p.licence = ok.into();
        assert_eq!(p.validate(), Ok(()), "{ok}");
    }
}

#[test]
fn provenance_accepts_calendar_shaped_dates_at_edges() {
    for ok in ["2026-01-01", "2026-12-31", "2026-02-31", "0000-01-01"] {
        let mut p = prov();
        p.retrieved = Some(ok.into());
        assert_eq!(p.validate(), Ok(()), "{ok}");
    }
}

#[test]
fn reason_new_has_no_span_and_owns_note() {
    let r = Reason::new("text.sentence.abbreviation", "Dr. is an abbreviation");
    assert_eq!(r.rule, "text.sentence.abbreviation");
    assert_eq!(r.span, None);
    assert_eq!(r.note, "Dr. is an abbreviation");
    let r2 = Reason::new("a.b", String::from("owned"));
    assert_eq!(r2.note, "owned");
}

#[test]
fn reason_at_records_span() {
    let r = Reason::at("a.b", sp(3, 7), "note");
    assert_eq!(r.span, Some(ByteRange::from(sp(3, 7))));
    assert_eq!(r.rule, "a.b");
    assert_eq!(r.note, "note");
    assert_ne!(r, Reason::new("a.b", "note"));
}

#[test]
fn verdict_new_has_no_reasons() {
    let v = Verdict::new(42);
    assert_eq!(v.value, 42);
    assert!(v.reasons.is_empty());
}

#[test]
fn verdict_because_appends_in_order() {
    let r1 = Reason::new("r.one", "1");
    let r2 = Reason::new("r.two", "2");
    let v = Verdict::new("x").because(r1.clone()).because(r2.clone());
    assert_eq!(v.value, "x");
    assert_eq!(v.reasons, vec![r1, r2]);
}

#[test]
fn verdict_map_changes_value_and_keeps_reasons() {
    let r = Reason::new("r.one", "1");
    let v = Verdict::new(4).because(r.clone()).map(|n| n.to_string());
    assert_eq!(v.value, "4");
    assert_eq!(v.reasons, vec![r]);
}

#[test]
fn verdict_and_then_uses_value_and_accumulates_reasons_in_order() {
    let r1 = Reason::new("r.one", "1");
    let r2 = Reason::at("r.two", sp(0, 1), "2");
    let r3 = Reason::new("r.three", "3");
    let v = Verdict::new(1)
        .because(r1.clone())
        .and_then(|n| Verdict::new(n + 10).because(r2.clone()).because(r3.clone()));
    assert_eq!(v.value, 11);
    assert_eq!(v.reasons, vec![r1, r2, r3]);
}

#[test]
fn verdict_and_then_with_no_reasons_on_either_side_is_empty() {
    let v = Verdict::new(1).and_then(|n| Verdict::new(n + 1));
    assert_eq!(v.value, 2);
    assert!(v.reasons.is_empty());
}

#[test]
fn verdict_and_then_can_change_value_type() {
    let r = Reason::new("r.one", "1");
    let v = Verdict::new(3usize).and_then(|n| Verdict::new("a".repeat(n)).because(r.clone()));
    assert_eq!(v.value, "aaa");
    assert_eq!(v.reasons, vec![r]);
}
