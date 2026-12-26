#![allow(missing_docs)]
//! Claims the `semanticant-pack` README makes (docs/README-CLAIMS-pack.md).
use semanticant_pack::{Pack, PackError, parse_manifest, sha256_hex};
use std::path::{Path, PathBuf};

fn readme() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap()
}

/// The README's TOML example, with its `<64 lowercase hex>` placeholder replaced by a real digest.
fn example_toml() -> String {
    let r = readme().replace("\r\n", "\n");
    let start = r.find("```toml\n").expect("a toml block") + "```toml\n".len();
    let end = start + r[start..].find("```").expect("block end");
    r[start..end].replace("<64 lowercase hex>", &"ab".repeat(32))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "semanticant-pack-claims-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn the_readme_toml_example_is_a_valid_manifest_with_the_fields_it_shows() {
    let m = parse_manifest(&example_toml()).expect("the README example parses and validates");
    assert_eq!(m.name, "demo-abbreviations");
    assert_eq!(m.version, "1.0.0");
    assert_eq!(m.kind, "abbreviations");
    assert_eq!(m.lang.as_ref().map(|l| l.as_str()), Some("en"));
    assert_eq!(m.provenance.licence, "MIT OR Apache-2.0");
    assert_eq!(m.provenance.retrieved.as_deref(), Some("2026-11-18"));
    assert_eq!(m.files.len(), 1);
    assert_eq!(m.files[0].name, "abbr.tsv");
}

/// The README example, completed with a real file, opens as a pack and serves the bytes and TSV rows.
#[test]
fn the_readme_example_opens_as_a_pack_once_its_file_exists() {
    let body = b"Dr\tDoctor\n";
    let toml = example_toml().replace(&"ab".repeat(32), &sha256_hex(body));
    let d = tmp("open");
    std::fs::write(d.join("pack.toml"), toml).unwrap();
    std::fs::write(d.join("abbr.tsv"), body).unwrap();
    std::fs::write(d.join("unlisted.txt"), b"ignored").unwrap(); // "Unlisted files ... are ignored"
    let p = Pack::open(&d).unwrap();
    assert_eq!(p.file("abbr.tsv"), Some(&body[..]));
    assert_eq!(p.tsv("abbr.tsv"), Some(vec![vec!["Dr", "Doctor"]]));
    assert_eq!(p.file("unlisted.txt"), None);
}

/// "verifies its SHA-256 before handing out any bytes": a changed byte yields no Pack at all.
#[test]
fn a_changed_byte_means_no_pack_and_no_bytes() {
    let body = b"Dr\tDoctor\n";
    let toml = example_toml().replace(&"ab".repeat(32), &sha256_hex(body));
    let d = tmp("tamper");
    std::fs::write(d.join("pack.toml"), toml).unwrap();
    std::fs::write(d.join("abbr.tsv"), b"Dr\tDoctoX\n").unwrap();
    assert!(matches!(
        Pack::open(&d),
        Err(PackError::ChecksumMismatch { .. })
    ));
}

/// The README links "Reading a pack" in the root README, and says it runs as a doctest.
#[test]
fn the_linked_root_readme_section_exists() {
    let root =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))
            .unwrap();
    assert!(root.lines().any(|l| l.trim() == "### Reading a pack"));
}
