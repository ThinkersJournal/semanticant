#![allow(missing_docs)]
//! Claims the `semanticant-core` README makes about types and the crate itself (docs/README-CLAIMS.md).
use semanticant_core::pack::Manifest;
use semanticant_core::{ByteRange, Provenance, Reason, Span, Verdict};
use std::path::Path;

fn debug_clone_eq<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
fn copy_hash_ord<T: Copy + std::hash::Hash + Ord + std::fmt::Debug + Eq>() {}
fn debug_clone_partial_eq<T: std::fmt::Debug + Clone + PartialEq>() {}

#[test]
fn reason_has_the_documented_field_types_and_derives() {
    debug_clone_eq::<Reason>();
    let r = Reason::new("a.b", "note");
    let _rule: &'static str = r.rule;
    let _note: String = r.note.clone();
    let _span: Option<ByteRange> = r.span;
    assert_eq!(r.clone(), r);
}

#[test]
fn byte_range_has_the_documented_derives() {
    copy_hash_ord::<ByteRange>();
    let a = ByteRange::from(Span::new(1, 4).unwrap());
    let b = a; // Copy
    assert_eq!(a, b);
    assert_eq!((a.start(), a.end()), (1, 4));
}

#[test]
fn verdict_has_the_documented_derives_for_a_partial_eq_value() {
    debug_clone_partial_eq::<Verdict<f64>>();
    let v = Verdict::new(1.5_f64).because(Reason::new("a.b", "n"));
    assert_eq!(v.clone(), v);
    assert!(format!("{v:?}").contains("a.b"));
}

#[test]
fn reason_at_takes_a_span_or_a_byte_range() {
    let s = Span::new(2, 5).unwrap();
    let from_span = Reason::at("a.b", s, "n");
    let from_range = Reason::at("a.b", ByteRange::from(s), "n");
    assert_eq!(from_span, from_range);
}

/// README: "One dependency, `ant-trace`" (read from this crate's own manifest).
#[test]
fn the_crate_has_exactly_one_dependency_ant_trace() {
    let toml =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let mut in_deps = false;
    let mut deps = Vec::new();
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            in_deps = line == "[dependencies]";
        } else if in_deps && !line.is_empty() && !line.starts_with('#') {
            deps.push(line.split('=').next().unwrap().trim().to_string());
        }
    }
    assert_eq!(deps, vec!["ant-trace".to_string()]);
}

/// README: "`#![forbid(unsafe_code)]`".
#[test]
fn the_crate_root_forbids_unsafe_code() {
    let lib =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).unwrap();
    assert!(lib.lines().any(|l| l.trim() == "#![forbid(unsafe_code)]"));
}

/// README: "`Manifest` and `Provenance` have public fields and no constructor or `Default`".
/// The public-fields half is a compile-time fact (struct literals); the no-Default half is
/// checked by name in the source: neither type derives or implements Default.
#[test]
fn manifest_and_provenance_are_struct_literals_without_default() {
    let src = |f: &str| {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(f)).unwrap()
    };
    for f in ["pack.rs", "provenance.rs"] {
        assert!(!src(f).contains("Default"), "{f} mentions Default");
    }
    let p = Provenance {
        source: "s".into(),
        licence: "MIT".into(),
        credit: "c".into(),
        url: None,
        retrieved: None,
    };
    let m = Manifest {
        name: "n".into(),
        version: "1".into(),
        kind: "k".into(),
        schema: semanticant_core::pack::SCHEMA_VERSION,
        lang: None,
        provenance: p,
        files: vec![],
    };
    assert!(m.validate().is_err()); // no files
}
