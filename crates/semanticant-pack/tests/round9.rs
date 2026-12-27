#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::pack::Sha256Hex;
use semanticant_core::{CoreError, LangTag, Provenance};
use semanticant_pack::parse_manifest;

fn prov(licence: &str) -> Provenance {
    Provenance {
        source: "s".into(),
        licence: licence.into(),
        credit: "c".into(),
        url: None,
        retrieved: None,
    }
}

const GOOD_FILE: &str = "[[files]]\nname = \"a.tsv\"\nsha256 = \"0000000000000000000000000000000000000000000000000000000000000000\"\n";

#[test]
fn provenance_takes_optional_url_and_retrieved_string_keys() {
    let toml = format!(
        "schema = 1\nname = \"n\"\nversion = \"1\"\nkind = \"k\"\n{GOOD_FILE}[provenance]\nsource = \"s\"\nlicence = \"MIT\"\ncredit = \"c\"\nurl = \"https://example.org/x\"\nretrieved = \"2026-01-02\"\n"
    );
    let m = parse_manifest(&toml).unwrap();
    assert_eq!(m.provenance.url.as_deref(), Some("https://example.org/x"));
    assert_eq!(m.provenance.retrieved.as_deref(), Some("2026-01-02"));
    // both keys may be left out
    let bare = toml.replace(
        "url = \"https://example.org/x\"\nretrieved = \"2026-01-02\"\n",
        "",
    );
    let m = parse_manifest(&bare).unwrap();
    assert_eq!((m.provenance.url, m.provenance.retrieved), (None, None));
}

#[test]
fn a_core_error_string_is_the_offending_input() {
    assert_eq!(
        LangTag::parse("e").unwrap_err(),
        CoreError::InvalidLangTag("e".into())
    );
    assert_eq!(
        prov("MIT OR").validate().unwrap_err(),
        CoreError::InvalidLicence("MIT OR".into())
    );
    let mut p = prov("MIT");
    p.retrieved = Some("2026-13-01".into());
    assert_eq!(
        p.validate().unwrap_err(),
        CoreError::InvalidDate("2026-13-01".into())
    );
    assert_eq!(
        Sha256Hex::parse("ABC").unwrap_err(),
        CoreError::InvalidChecksum("ABC".into())
    );
    let toml = format!(
        "schema = 1\nname = \"n\"\nversion = \"1\"\nkind = \"k\"\n{}{GOOD_FILE}[provenance]\nsource = \"s\"\nlicence = \"MIT\"\ncredit = \"c\"\n",
        GOOD_FILE
    );
    let err = parse_manifest(&toml).unwrap_err();
    assert!(
        matches!(err, semanticant_pack::PackError::Invalid(CoreError::DuplicateFile(ref f)) if f == "a.tsv"),
        "{err:?}"
    );
    let bad = toml
        .replacen("a.tsv", "../x", 1)
        .replacen("a.tsv", "b.tsv", 1);
    let err = parse_manifest(&bad).unwrap_err();
    assert!(
        matches!(err, semanticant_pack::PackError::Invalid(CoreError::InvalidFileName(ref f)) if f == "../x"),
        "{err:?}"
    );
}

#[test]
fn the_licence_shape_grammar() {
    for ok in [
        "MIT",
        "MIT OR Apache-2.0",
        "(MIT OR Apache-2.0) AND BSD-3-Clause",
        "GPL-2.0+ WITH Classpath-exception-2.0",
        "LicenseRef-a:b",
        "((MIT))",
    ] {
        assert_eq!(prov(ok).validate(), Ok(()), "{ok}");
    }
    for bad in [
        "MIT OR",
        "OR MIT",
        "()",
        "(MIT",
        "MIT)",
        "MIT Apache-2.0",
        "mit or apache-2.0",
        "MIT_X",
        "MIT AND OR Apache-2.0",
    ] {
        assert_eq!(
            prov(bad).validate(),
            Err(CoreError::InvalidLicence(bad.into())),
            "{bad}"
        );
    }
}
