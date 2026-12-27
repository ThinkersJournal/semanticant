#![allow(missing_docs)]
//! README sentence added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{CoreError, Provenance, Span};

#[test]
fn two_empty_spans_never_overlap_even_when_equal() {
    let e = Span::new(2, 2).unwrap();
    assert!(!e.overlaps(&e));
    assert!(!Span::new(0, 0).unwrap().overlaps(&Span::new(0, 5).unwrap()));
    assert!(!Span::new(5, 5).unwrap().overlaps(&Span::new(0, 5).unwrap()));
    // inside another span, strictly, it does
    assert!(Span::new(2, 2).unwrap().overlaps(&Span::new(0, 5).unwrap()));
}

fn manifest() -> Manifest {
    Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: "cues".into(),
        schema: SCHEMA_VERSION,
        lang: None,
        provenance: Provenance {
            source: "s".into(),
            licence: "MIT".into(),
            credit: "c".into(),
            url: None,
            retrieved: None,
        },
        files: vec![FileEntry {
            name: "a.tsv".into(),
            sha256: Sha256Hex::parse(&"0".repeat(64)).unwrap(),
        }],
    }
}

#[test]
fn error_payloads_are_the_whole_offending_input() {
    let mut m = manifest();
    m.provenance.retrieved = Some("2026-13-01".into());
    assert_eq!(
        m.validate(),
        Err(CoreError::InvalidDate("2026-13-01".into()))
    );
    m.provenance.retrieved = Some("26-1-1".into());
    assert_eq!(m.validate(), Err(CoreError::InvalidDate("26-1-1".into())));
    let mut m = manifest();
    m.provenance.licence = "MIT OR".into();
    assert_eq!(
        m.validate(),
        Err(CoreError::InvalidLicence("MIT OR".into()))
    );
    let mut m = manifest();
    m.files.push(m.files[0].clone());
    assert_eq!(m.validate(), Err(CoreError::DuplicateFile("a.tsv".into())));
    let mut m = manifest();
    m.schema = 7;
    assert_eq!(m.validate(), Err(CoreError::UnsupportedSchema(7)));
}
