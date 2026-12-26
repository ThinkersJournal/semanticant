#![allow(missing_docs)]
//! Claims the `semanticant-cues` README makes (docs/README-CLAIMS-cues.md).
use semanticant_core::{LangTag, Verdict};
use semanticant_cues::*;
use semanticant_text::{Segmenter, UaxSegmenter};
use std::path::Path;

fn cues(text: &str, rules: &CueRules) -> Vec<Verdict<Cue>> {
    let toks = UaxSegmenter::new().tokens(text, &LangTag::parse("und").unwrap());
    find_cues(&toks, rules)
}

fn scope_text(text: &str, v: &Verdict<Cue>) -> Option<String> {
    v.value.scope.map(|s| s.slice(text).unwrap().to_string())
}

fn no_cue() -> CueRules {
    CueRules::new().with_cue("no", CueKind::Negation, Direction::Forward, 5, 1.0)
}

/// README: "no cough or fever" scopes both (as intended).
#[test]
fn no_cough_or_fever_scopes_both() {
    let t = "no cough or fever";
    let r = cues(t, &no_cue());
    assert_eq!(r.len(), 1);
    assert_eq!(scope_text(t, &r[0]), Some("cough or fever".to_string()));
}

/// README: "no one came but we did" stops at "but" only if the pack lists it.
#[test]
fn but_ends_the_scope_only_when_it_is_a_listed_terminator() {
    let t = "no one came but we did";
    let without = cues(t, &no_cue());
    assert_eq!(
        scope_text(t, &without[0]),
        Some("one came but we did".to_string())
    );
    let with = cues(t, &no_cue().with_terminator("but"));
    assert_eq!(scope_text(t, &with[0]), Some("one came".to_string()));
}

/// README: "up to `window` tokens".
#[test]
fn the_scope_is_at_most_window_tokens() {
    let t = "no a b c d e f";
    let rules = CueRules::new().with_cue("no", CueKind::Negation, Direction::Forward, 3, 1.0);
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("a b c".to_string()));
}

/// RULES.md: the default sentence-end tokens include the CJK full stop.
#[test]
fn the_default_sentence_ends_include_the_ideographic_full_stop() {
    let t = "no cough\u{3002} fever";
    let r = cues(t, &no_cue());
    assert_eq!(scope_text(t, &r[0]), Some("cough".to_string()));
    assert!(
        r[0].reasons
            .iter()
            .any(|x| x.rule == "cues.scope.sentence_end")
    );
}

/// README: "Format and reason ids: `RULES.md`": every `cues.*` id in `src/` is listed there.
#[test]
fn every_rule_id_the_crate_emits_is_listed_in_rules_md() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(dir.join("RULES.md")).unwrap();
    let mut ids = Vec::new();
    for e in std::fs::read_dir(dir.join("src")).unwrap() {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"cues.") {
            let tail = &rest[i + 1..];
            let end = tail.find('"').unwrap();
            let id = &tail[..end];
            if !id.ends_with(".tsv")
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '.' || c == '_')
            {
                ids.push(id.to_string());
            }
            rest = &tail[end + 1..];
        }
    }
    ids.sort();
    ids.dedup();
    assert!(ids.len() >= 6, "the scan found {ids:?}; it is broken");
    for id in &ids {
        assert!(
            rules.contains(&format!("`{id}`")),
            "{id} is emitted but not in RULES.md"
        );
    }
}

/// README links "Finding cues" in the root README.
#[test]
fn the_linked_root_readme_section_exists() {
    let root =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))
            .unwrap();
    assert!(root.lines().any(|l| l.trim() == "### Finding cues"));
}
