#![allow(missing_docs)]
//! API-level tests for semanticant-pack. Error paths first, then documented behaviour.
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{CoreError, LangTag, Provenance};
use semanticant_pack::{Pack, PackError, manifest_to_toml, parse_manifest, sha256_hex};
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- helpers

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("semanticant-pack-api-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn mf(names: &[&str]) -> Manifest {
    Manifest {
        name: "demo".into(),
        version: "1.0.0".into(),
        kind: "abbreviations".into(),
        schema: SCHEMA_VERSION,
        lang: Some(LangTag::parse("en").unwrap()),
        provenance: Provenance {
            source: "S".into(),
            licence: "MIT".into(),
            credit: "C".into(),
            url: None,
            retrieved: None,
        },
        files: names
            .iter()
            .map(|n| FileEntry {
                name: (*n).into(),
                sha256: Sha256Hex::parse(&sha256_hex(b"x")).unwrap(),
            })
            .collect(),
    }
}

fn pack_with(name: &str, bytes: &[u8]) -> Pack {
    let mut m = mf(&[name]);
    m.files[0].sha256 = Sha256Hex::parse(&sha256_hex(bytes)).unwrap();
    let mut f = HashMap::new();
    f.insert(name.to_string(), bytes.to_vec());
    Pack::from_parts(m, f).unwrap()
}

const TOP: &str =
    "schema = 1\nname = \"demo\"\nversion = \"1.0.0\"\nkind = \"abbreviations\"\nlang = \"en\"\n";
const PROV: &str = "[provenance]\nsource = \"S\"\nlicence = \"MIT\"\ncredit = \"C\"\n";

fn files_ok() -> String {
    format!(
        "[{{ name = \"a.tsv\", sha256 = \"{}\" }}]",
        sha256_hex(b"x")
    )
}

fn text(top: &str, files: &str, tail: &str) -> String {
    format!("{top}files = {files}\n{tail}")
}

fn good() -> String {
    text(TOP, &files_ok(), PROV)
}

fn err(t: &str) -> PackError {
    parse_manifest(t).unwrap_err()
}

// ---------------------------------------------------------------- error paths: parse_manifest

#[test]
fn parse_manifest_good_text_is_the_baseline_for_the_bad_cases() {
    assert!(parse_manifest(&good()).is_ok());
}

#[test]
fn parse_manifest_rejects_invalid_toml_with_the_toml_variant_and_prefix() {
    let e = err("name = = nope [");
    assert!(matches!(e, PackError::Toml(_)));
    assert!(e.to_string().starts_with("pack.toml is not valid TOML: "));
}

#[test]
fn parse_manifest_rejects_a_schema_outside_u32_as_a_schema_field_error() {
    for bad in ["schema = 4294967296", "schema = -1"] {
        let t = good().replace("schema = 1", bad);
        let e = err(&t);
        assert!(matches!(e, PackError::Field("schema")), "{bad}: {e}");
        assert_eq!(e.to_string(), "pack.toml: missing or mistyped key `schema`");
    }
}

#[test]
fn parse_manifest_rejects_schema_zero_and_two_as_unsupported() {
    for n in [0u32, 2] {
        let t = good().replace("schema = 1", &format!("schema = {n}"));
        let e = err(&t);
        assert!(
            matches!(&e, PackError::Invalid(CoreError::UnsupportedSchema(v)) if *v == n),
            "{e}"
        );
        assert_eq!(
            e.to_string(),
            format!("pack manifest refused: unsupported pack schema version: {n}")
        );
    }
}

#[test]
fn parse_manifest_names_each_missing_top_level_key() {
    for (key, line) in [
        ("name", "name = \"demo\"\n"),
        ("version", "version = \"1.0.0\"\n"),
        ("kind", "kind = \"abbreviations\"\n"),
    ] {
        assert!(TOP.contains(line));
        let top = TOP.replace(line, "");
        let e = err(&text(&top, &files_ok(), PROV));
        assert!(matches!(&e, PackError::Field(k) if *k == key), "{key}: {e}");
    }
}

#[test]
fn parse_manifest_rejects_a_mistyped_top_level_key() {
    let top = TOP.replace("version = \"1.0.0\"", "version = 5");
    assert!(matches!(
        err(&text(&top, &files_ok(), PROV)),
        PackError::Field("version")
    ));
    let top = TOP.replace("lang = \"en\"", "lang = 5");
    assert!(matches!(
        err(&text(&top, &files_ok(), PROV)),
        PackError::Field("lang")
    ));
}

#[test]
fn parse_manifest_names_each_missing_provenance_key() {
    for key in ["source", "licence", "credit"] {
        let tail: String = PROV
            .lines()
            .filter(|l| !l.starts_with(key))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_ne!(tail, PROV);
        let e = err(&text(TOP, &files_ok(), &tail));
        assert!(matches!(&e, PackError::Field(k) if *k == key), "{key}: {e}");
    }
}

#[test]
fn parse_manifest_rejects_a_mistyped_optional_provenance_key() {
    let tail = format!("{PROV}url = 5\n");
    assert!(matches!(
        err(&text(TOP, &files_ok(), &tail)),
        PackError::Field("url")
    ));
    let tail = format!("{PROV}retrieved = 5\n");
    assert!(matches!(
        err(&text(TOP, &files_ok(), &tail)),
        PackError::Field("retrieved")
    ));
}

#[test]
fn parse_manifest_rejects_provenance_that_is_not_a_table() {
    let top = format!("{TOP}provenance = 5\n");
    assert!(matches!(
        err(&text(&top, &files_ok(), "")),
        PackError::Field("provenance")
    ));
}

#[test]
fn parse_manifest_rejects_files_that_is_not_an_array_of_tables() {
    for files in ["\"nope\"", "[1]"] {
        let e = err(&text(TOP, files, PROV));
        assert!(matches!(e, PackError::Field("files")), "{files}: {e}");
    }
}

#[test]
fn parse_manifest_rejects_an_empty_files_list_as_an_empty_field() {
    let e = err(&text(TOP, "[]", PROV));
    assert!(matches!(
        e,
        PackError::Invalid(CoreError::EmptyField("files"))
    ));
    assert_eq!(
        e.to_string(),
        "pack manifest refused: required field is empty: files"
    );
}

#[test]
fn parse_manifest_rejects_a_file_entry_missing_name_or_sha256() {
    let no_name = format!("[{{ sha256 = \"{}\" }}]", sha256_hex(b"x"));
    assert!(matches!(
        err(&text(TOP, &no_name, PROV)),
        PackError::Field("name")
    ));
    assert!(matches!(
        err(&text(TOP, "[{ name = \"a.tsv\" }]", PROV)),
        PackError::Field("sha256")
    ));
}

#[test]
fn parse_manifest_rejects_a_short_checksum_naming_it() {
    let e = err(&text(TOP, "[{ name = \"a.tsv\", sha256 = \"abc\" }]", PROV));
    assert!(
        matches!(&e, PackError::Invalid(CoreError::InvalidChecksum(s)) if s.as_str() == "abc"),
        "{e}"
    );
    assert_eq!(
        e.to_string(),
        "pack manifest refused: invalid checksum (want 64 lowercase hex): \"abc\""
    );
}

#[test]
fn parse_manifest_rejects_blank_name_version_and_kind() {
    for (from, to, field) in [
        ("name = \"demo\"", "name = \"  \"", "name"),
        ("version = \"1.0.0\"", "version = \"\"", "version"),
        ("kind = \"abbreviations\"", "kind = \"\"", "kind"),
    ] {
        let top = TOP.replace(from, to);
        let e = err(&text(&top, &files_ok(), PROV));
        assert!(
            matches!(&e, PackError::Invalid(CoreError::EmptyField(f)) if *f == field),
            "{field}: {e}"
        );
    }
}

#[test]
fn parse_manifest_rejects_empty_credit_licence_and_source() {
    for (from, field) in [
        ("credit = \"C\"", "credit"),
        ("licence = \"MIT\"", "licence"),
        ("source = \"S\"", "source"),
    ] {
        let tail = PROV.replace(from, &format!("{field} = \"\""));
        let e = err(&text(TOP, &files_ok(), &tail));
        assert!(
            matches!(&e, PackError::Invalid(CoreError::EmptyField(f)) if *f == field),
            "{field}: {e}"
        );
    }
}

#[test]
fn parse_manifest_rejects_a_malformed_licence_expression() {
    let tail = PROV.replace("licence = \"MIT\"", "licence = \"MIT AND\"");
    let e = err(&text(TOP, &files_ok(), &tail));
    assert!(
        matches!(&e, PackError::Invalid(CoreError::InvalidLicence(s)) if s.as_str() == "MIT AND"),
        "{e}"
    );
}

#[test]
fn parse_manifest_rejects_a_slash_separated_retrieved_date() {
    let tail = format!("{PROV}retrieved = \"2026/11/18\"\n");
    let e = err(&text(TOP, &files_ok(), &tail));
    assert!(
        matches!(&e, PackError::Invalid(CoreError::InvalidDate(s)) if s.as_str() == "2026/11/18"),
        "{e}"
    );
}

#[test]
fn parse_manifest_rejects_a_bad_language_tag() {
    let top = TOP.replace("lang = \"en\"", "lang = \"e\"");
    let e = err(&text(&top, &files_ok(), PROV));
    assert!(
        matches!(&e, PackError::Invalid(CoreError::InvalidLangTag(s)) if s.as_str() == "e"),
        "{e}"
    );
}

#[test]
fn parse_manifest_rejects_duplicate_file_names() {
    let one = format!("{{ name = \"a.tsv\", sha256 = \"{}\" }}", sha256_hex(b"x"));
    let files = format!("[{one}, {one}]");
    let e = err(&text(TOP, &files, PROV));
    assert!(
        matches!(&e, PackError::Invalid(CoreError::DuplicateFile(n)) if n.as_str() == "a.tsv"),
        "{e}"
    );
    assert_eq!(
        e.to_string(),
        "pack manifest refused: duplicate pack file: \"a.tsv\""
    );
}

// ---------------------------------------------------------------- error paths: from_parts / open

#[test]
fn from_parts_refuses_every_unsafe_file_name() {
    for bad in [
        "", "/abs", "../x", "a/../b", "a//b", "./a", "a\\b", "c:x", "a/", "a\0b",
    ] {
        let m = mf(&[bad]);
        let e = Pack::from_parts(m, HashMap::new()).unwrap_err();
        assert!(
            matches!(&e, PackError::Invalid(CoreError::InvalidFileName(n)) if n.as_str() == bad),
            "{bad:?}: {e}"
        );
    }
}

#[test]
fn from_parts_refuses_a_manifest_with_no_files() {
    let e = Pack::from_parts(mf(&[]), HashMap::new()).unwrap_err();
    assert!(matches!(
        e,
        PackError::Invalid(CoreError::EmptyField("files"))
    ));
}

#[test]
fn from_parts_validates_the_manifest_before_looking_for_files() {
    let mut m = mf(&["a.tsv"]);
    m.provenance.credit = String::new();
    let e = Pack::from_parts(m, HashMap::new()).unwrap_err();
    assert!(matches!(
        e,
        PackError::Invalid(CoreError::EmptyField("credit"))
    ));
}

#[test]
fn from_parts_reports_the_first_missing_file_in_manifest_order() {
    let m = mf(&["a.tsv", "b.tsv"]);
    let e = Pack::from_parts(m, HashMap::new()).unwrap_err();
    assert!(matches!(&e, PackError::Missing(n) if n == "a.tsv"));
    assert_eq!(e.to_string(), "listed file is missing: a.tsv");
}

#[test]
fn from_parts_names_the_second_file_when_only_it_is_corrupt() {
    let m = mf(&["a.tsv", "b.tsv"]);
    let mut f = HashMap::new();
    f.insert("a.tsv".to_string(), b"x".to_vec());
    f.insert("b.tsv".to_string(), b"z".to_vec());
    match Pack::from_parts(m, f).unwrap_err() {
        PackError::ChecksumMismatch {
            file,
            expected,
            actual,
        } => {
            assert_eq!(file, "b.tsv");
            assert_eq!(expected, sha256_hex(b"x"));
            assert_eq!(actual, sha256_hex(b"z"));
        }
        other => panic!("expected mismatch, got {other:?}"),
    }
}

#[test]
fn checksum_mismatch_display_names_file_and_both_digests() {
    let m = mf(&["a.tsv"]);
    let mut f = HashMap::new();
    f.insert("a.tsv".to_string(), b"z".to_vec());
    let e = Pack::from_parts(m, f).unwrap_err();
    assert_eq!(
        e.to_string(),
        format!(
            "checksum mismatch for a.tsv: manifest says {}, file is {}",
            sha256_hex(b"x"),
            sha256_hex(b"z")
        )
    );
}

#[test]
fn open_refuses_a_directory_without_a_manifest_naming_the_path() {
    let d = tmp("nomanifest");
    let e = Pack::open(&d).unwrap_err();
    match &e {
        PackError::Io { path, .. } => assert_eq!(path, &d.join("pack.toml")),
        other => panic!("expected Io, got {other:?}"),
    }
    assert!(e.to_string().starts_with("cannot read "));
    assert!(e.to_string().contains("pack.toml"));
    assert!(e.source().is_some());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_refuses_a_directory_that_does_not_exist() {
    let d = std::env::temp_dir().join(format!(
        "semanticant-pack-api-{}-absent",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    assert!(matches!(Pack::open(&d), Err(PackError::Io { .. })));
}

#[test]
fn open_refuses_an_unparseable_manifest_on_disk() {
    let d = tmp("badtoml");
    std::fs::write(d.join("pack.toml"), "not = [toml").unwrap();
    assert!(matches!(Pack::open(&d), Err(PackError::Toml(_))));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_refuses_a_manifest_that_lacks_a_licence_without_touching_listed_files() {
    let d = tmp("nolicence");
    let tail = PROV.replace("licence = \"MIT\"\n", "");
    std::fs::write(d.join("pack.toml"), text(TOP, &files_ok(), &tail)).unwrap();
    // a.tsv is not even created: the manifest is refused first.
    let e = Pack::open(&d).unwrap_err();
    assert!(matches!(e, PackError::Field("licence")), "{e}");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_reports_a_listed_file_in_a_missing_subdirectory_as_missing() {
    let d = tmp("missingsub");
    let m = mf(&["sub/b.tsv"]);
    std::fs::write(d.join("pack.toml"), manifest_to_toml(&m)).unwrap();
    let e = Pack::open(&d).unwrap_err();
    assert!(
        matches!(&e, PackError::Missing(n) if n == "sub/b.tsv"),
        "{e}"
    );
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_refuses_a_file_whose_checksum_differs_when_emptied() {
    let d = tmp("emptied");
    let m = mf(&["a.tsv"]);
    std::fs::write(d.join("pack.toml"), manifest_to_toml(&m)).unwrap();
    std::fs::write(d.join("a.tsv"), b"").unwrap();
    match Pack::open(&d).unwrap_err() {
        PackError::ChecksumMismatch { actual, .. } => assert_eq!(
            actual,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        ),
        other => panic!("expected mismatch, got {other:?}"),
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_reports_a_listed_directory_as_an_io_error_naming_it() {
    let d = tmp("listeddir");
    let m = mf(&["a.tsv"]);
    std::fs::write(d.join("pack.toml"), manifest_to_toml(&m)).unwrap();
    std::fs::create_dir(d.join("a.tsv")).unwrap();
    match Pack::open(&d).unwrap_err() {
        PackError::Io { path, .. } => assert_eq!(path, d.join("a.tsv")),
        other => panic!("expected Io, got {other:?}"),
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn open_refuses_a_listed_file_that_is_a_symlink() {
    let d = tmp("symlink");
    let m = mf(&["a.tsv"]);
    std::fs::write(d.join("pack.toml"), manifest_to_toml(&m)).unwrap();
    // The target holds exactly the bytes the manifest checksums, so only the symlink can refuse it.
    std::fs::write(d.join("real.tsv"), b"x").unwrap();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(d.join("real.tsv"), d.join("a.tsv"));
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(d.join("real.tsv"), d.join("a.tsv"));
    if let Err(e) = made {
        // Windows without the symlink privilege cannot make one; say so rather than pass silently.
        eprintln!(
            "SKIPPED open_refuses_a_listed_file_that_is_a_symlink: cannot create a symlink here: {e}"
        );
        std::fs::remove_dir_all(d).unwrap();
        return;
    }
    let e = Pack::open(&d).unwrap_err();
    assert!(matches!(&e, PackError::Symlink(n) if n == "a.tsv"), "{e}");
    std::fs::remove_dir_all(d).unwrap();
}

// ---------------------------------------------------------------- PackError Display / source / From

#[test]
fn pack_error_io_display_and_source() {
    let e = PackError::Io {
        path: PathBuf::from("dir/pack.toml"),
        source: std::io::Error::other("boom"),
    };
    assert_eq!(e.to_string(), "cannot read dir/pack.toml: boom");
    assert_eq!(e.source().unwrap().to_string(), "boom");
}

#[test]
fn pack_error_toml_display_has_no_source() {
    let e = PackError::Toml("oops".into());
    assert_eq!(e.to_string(), "pack.toml is not valid TOML: oops");
    assert!(e.source().is_none());
}

#[test]
fn pack_error_field_display_quotes_the_key() {
    let e = PackError::Field("name");
    assert_eq!(e.to_string(), "pack.toml: missing or mistyped key `name`");
    assert!(e.source().is_none());
}

#[test]
fn pack_error_invalid_display_and_source_is_the_core_error() {
    let e = PackError::Invalid(CoreError::EmptyField("licence"));
    assert_eq!(
        e.to_string(),
        "pack manifest refused: required field is empty: licence"
    );
    assert_eq!(
        e.source().unwrap().to_string(),
        "required field is empty: licence"
    );
}

#[test]
fn pack_error_missing_and_symlink_display() {
    let m = PackError::Missing("a.tsv".into());
    assert_eq!(m.to_string(), "listed file is missing: a.tsv");
    assert!(m.source().is_none());
    let s = PackError::Symlink("a.tsv".into());
    assert_eq!(s.to_string(), "listed file is a symlink: a.tsv");
    assert!(s.source().is_none());
}

#[test]
fn pack_error_checksum_mismatch_has_no_source() {
    let e = PackError::ChecksumMismatch {
        file: "f".into(),
        expected: "e".into(),
        actual: "a".into(),
    };
    assert_eq!(
        e.to_string(),
        "checksum mismatch for f: manifest says e, file is a"
    );
    assert!(e.source().is_none());
}

#[test]
fn pack_error_from_core_error_wraps_as_invalid() {
    let e = PackError::from(CoreError::UnsupportedSchema(9));
    assert!(matches!(
        e,
        PackError::Invalid(CoreError::UnsupportedSchema(9))
    ));
    assert_eq!(
        e.to_string(),
        "pack manifest refused: unsupported pack schema version: 9"
    );
}

#[test]
fn pack_error_debug_names_the_variant() {
    assert!(format!("{:?}", PackError::Missing("a".into())).starts_with("Missing"));
}

// ---------------------------------------------------------------- sha256_hex

#[test]
fn sha256_hex_matches_published_vectors() {
    assert_eq!(
        sha256_hex(b"hello"),
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert_eq!(
        sha256_hex(b"The quick brown fox jumps over the lazy dog"),
        "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
    );
    // 56 bytes: forces a second padding block.
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn sha256_hex_is_64_lowercase_hex_and_accepted_by_sha256hex_parse() {
    let h = sha256_hex(&[0u8, 255, 7]);
    assert_eq!(h.len(), 64);
    assert!(
        h.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    assert_eq!(Sha256Hex::parse(&h).unwrap().as_str(), h);
}

// ---------------------------------------------------------------- parse_manifest success

#[test]
fn parse_manifest_reads_every_field_exactly() {
    let tail = format!("{PROV}url = \"https://example.org\"\nretrieved = \"2026-11-18\"\n");
    let m = parse_manifest(&text(TOP, &files_ok(), &tail)).unwrap();
    assert_eq!(m.name, "demo");
    assert_eq!(m.version, "1.0.0");
    assert_eq!(m.kind, "abbreviations");
    assert_eq!(m.schema, 1);
    assert_eq!(m.lang.as_ref().unwrap().to_string(), "en");
    assert_eq!(m.provenance.source, "S");
    assert_eq!(m.provenance.licence, "MIT");
    assert_eq!(m.provenance.credit, "C");
    assert_eq!(m.provenance.url.as_deref(), Some("https://example.org"));
    assert_eq!(m.provenance.retrieved.as_deref(), Some("2026-11-18"));
    assert_eq!(m.files.len(), 1);
    assert_eq!(m.files[0].name, "a.tsv");
    assert_eq!(m.files[0].sha256.as_str(), sha256_hex(b"x"));
}

#[test]
fn parse_manifest_without_lang_url_or_retrieved_gives_none() {
    let top = TOP.replace("lang = \"en\"\n", "");
    let m = parse_manifest(&text(&top, &files_ok(), PROV)).unwrap();
    assert!(m.lang.is_none());
    assert!(m.provenance.url.is_none());
    assert!(m.provenance.retrieved.is_none());
}

#[test]
fn parse_manifest_canonicalises_the_language_tag() {
    let top = TOP.replace("lang = \"en\"", "lang = \"EN-latn-us\"");
    let m = parse_manifest(&text(&top, &files_ok(), PROV)).unwrap();
    assert_eq!(m.lang.unwrap().to_string(), "en-Latn-US");
}

#[test]
fn parse_manifest_ignores_unknown_keys() {
    let top = format!("{TOP}future_key = 1\n");
    let tail = format!("{PROV}note = \"hi\"\n");
    let m = parse_manifest(&text(&top, &files_ok(), &tail)).unwrap();
    assert_eq!(m.name, "demo");
}

#[test]
fn parse_manifest_accepts_a_compound_licence_and_nested_file_name() {
    let tail = PROV.replace("MIT", "(MIT OR Apache-2.0) AND CC0-1.0");
    let files = format!(
        "[{{ name = \"sub/dir/b.tsv\", sha256 = \"{}\" }}]",
        sha256_hex(b"x")
    );
    let m = parse_manifest(&text(TOP, &files, &tail)).unwrap();
    assert_eq!(m.provenance.licence, "(MIT OR Apache-2.0) AND CC0-1.0");
    assert_eq!(m.files[0].name, "sub/dir/b.tsv");
}

#[test]
fn parse_manifest_keeps_file_order() {
    let h = sha256_hex(b"x");
    let files = format!(
        "[{{ name = \"z.tsv\", sha256 = \"{h}\" }}, {{ name = \"a.tsv\", sha256 = \"{h}\" }}]"
    );
    let m = parse_manifest(&text(TOP, &files, PROV)).unwrap();
    let names: Vec<&str> = m.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["z.tsv", "a.tsv"]);
}

// ---------------------------------------------------------------- manifest_to_toml

#[test]
fn manifest_to_toml_emits_schema_and_provenance_sections() {
    let t = manifest_to_toml(&mf(&["a.tsv"]));
    assert!(t.contains("schema = 1"), "{t}");
    assert!(t.contains("[provenance]"), "{t}");
    assert!(t.contains("a.tsv"), "{t}");
    assert!(t.contains(&sha256_hex(b"x")), "{t}");
}

#[test]
fn manifest_to_toml_omits_absent_optional_fields() {
    let t = manifest_to_toml(&mf(&["a.tsv"]));
    let mut m = mf(&["a.tsv"]);
    m.lang = None;
    let t2 = manifest_to_toml(&m);
    assert!(t.contains("lang"), "{t}");
    assert!(!t2.contains("lang"), "{t2}");
    assert!(!t.contains("url"), "{t}");
    assert!(!t.contains("retrieved"), "{t}");
}

#[test]
fn manifest_to_toml_does_not_validate_but_parse_manifest_then_refuses() {
    let mut m = mf(&["a.tsv"]);
    m.provenance.licence = String::new();
    let t = manifest_to_toml(&m);
    let e = parse_manifest(&t).unwrap_err();
    assert_eq!(
        e.to_string(),
        "pack manifest refused: required field is empty: licence"
    );
}

#[test]
fn manifest_to_toml_roundtrips_url_retrieved_and_two_files() {
    let mut m = mf(&["a.tsv", "sub/b.tsv"]);
    m.provenance.url = Some("https://example.org/x?y=1".into());
    m.provenance.retrieved = Some("2026-12-21".into());
    assert_eq!(parse_manifest(&manifest_to_toml(&m)).unwrap(), m);
}

// ---------------------------------------------------------------- Pack accessors

#[test]
fn open_serves_nested_files_and_reports_unlisted_and_wrongly_cased_names_as_none() {
    let d = tmp("nested");
    let data: &[u8] = b"k\tv\n";
    let mut m = mf(&["sub/dir/b.tsv"]);
    m.files[0].sha256 = Sha256Hex::parse(&sha256_hex(data)).unwrap();
    std::fs::write(d.join("pack.toml"), manifest_to_toml(&m)).unwrap();
    std::fs::create_dir_all(d.join("sub/dir")).unwrap();
    std::fs::write(d.join("sub/dir/b.tsv"), data).unwrap();
    let p = Pack::open(Path::new(&d)).unwrap();
    assert_eq!(p.text("sub/dir/b.tsv"), Some("k\tv\n"));
    assert_eq!(p.tsv("sub/dir/b.tsv").unwrap(), vec![vec!["k", "v"]]);
    assert_eq!(p.file("SUB/dir/b.tsv"), None);
    assert_eq!(p.file(""), None);
    assert_eq!(p.manifest().files.len(), 1);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn pack_clone_serves_the_same_bytes() {
    let p = pack_with("a.tsv", b"x");
    let q = p.clone();
    assert_eq!(q.file("a.tsv"), Some(&b"x"[..]));
    assert_eq!(q.manifest(), p.manifest());
    assert!(format!("{p:?}").contains("Pack"));
}

#[test]
fn text_and_tsv_of_an_unlisted_name_are_none() {
    let p = pack_with("a.tsv", b"x");
    assert_eq!(p.text("other"), None);
    assert!(p.tsv("other").is_none());
}

#[test]
fn tsv_of_non_utf8_bytes_is_none() {
    let p = pack_with("b.bin", &[0xff, 0xfe, b'\t', b'a']);
    assert!(p.tsv("b.bin").is_none());
}

#[test]
fn tsv_of_an_empty_file_is_an_empty_list() {
    let p = pack_with("e.tsv", b"");
    assert_eq!(p.file("e.tsv"), Some(&b""[..]));
    assert_eq!(p.tsv("e.tsv").unwrap(), Vec::<Vec<&str>>::new());
}

#[test]
fn tsv_of_only_comments_and_blank_lines_is_an_empty_list() {
    let p = pack_with("c.tsv", b"# one\n\n   \n\t\n#two\t3\n");
    assert_eq!(p.tsv("c.tsv").unwrap(), Vec::<Vec<&str>>::new());
}

#[test]
fn tsv_keeps_empty_fields_between_and_after_tabs() {
    let p = pack_with("f.tsv", b"a\t\tb\nc\t\n\td\n");
    assert_eq!(
        p.tsv("f.tsv").unwrap(),
        vec![vec!["a", "", "b"], vec!["c", ""], vec!["", "d"]]
    );
}

#[test]
fn tsv_single_column_row_and_no_trailing_newline() {
    let p = pack_with("s.tsv", b"solo\nlast\trow");
    assert_eq!(
        p.tsv("s.tsv").unwrap(),
        vec![vec!["solo"], vec!["last", "row"]]
    );
}

#[test]
fn tsv_strips_crlf_line_endings() {
    let p = pack_with("w.tsv", b"a\tb\r\nc\td\r\n");
    assert_eq!(
        p.tsv("w.tsv").unwrap(),
        vec![vec!["a", "b"], vec!["c", "d"]]
    );
}

#[test]
fn tsv_only_skips_comments_that_start_in_column_zero() {
    let p = pack_with("h.tsv", b" #indented\na\t#b\n#real\n");
    assert_eq!(
        p.tsv("h.tsv").unwrap(),
        vec![vec![" #indented"], vec!["a", "#b"]]
    );
}

#[test]
fn text_returns_the_exact_utf8_content() {
    let p = pack_with("u.txt", "naïve ✓\n".as_bytes());
    assert_eq!(p.text("u.txt"), Some("naïve ✓\n"));
    assert_eq!(p.file("u.txt").unwrap().len(), "naïve ✓\n".len());
}

#[test]
fn from_parts_returns_a_pack_whose_manifest_equals_the_input() {
    let m = mf(&["a.tsv"]);
    let mut f = HashMap::new();
    f.insert("a.tsv".to_string(), b"x".to_vec());
    let p = Pack::from_parts(m.clone(), f).unwrap();
    assert_eq!(p.manifest(), &m);
}
