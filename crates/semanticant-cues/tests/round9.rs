#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance, Verdict};
use semanticant_cues::*;
use semanticant_pack::{Pack, sha256_hex};
use semanticant_text::{Segmenter, UaxSegmenter};
use std::collections::HashMap;

fn cues(text: &str, rules: &CueRules) -> Vec<Verdict<Cue>> {
    let toks = UaxSegmenter::new().tokens(text, &LangTag::parse("und").unwrap());
    find_cues(&toks, rules)
}
fn is_send_sync<T: Send + Sync>() {}

#[test]
fn the_rules_types_are_send_and_sync() {
    is_send_sync::<CueRules>();
    is_send_sync::<Cue>();
}

// An empty scope has the reason `cues.scope.empty`, whose note names what stopped the scan, except a
// Backward cue on the very first token, which gets `cues.scope.text_edge` (also without a span).
#[test]
fn an_empty_scope_is_scope_empty_or_for_a_first_token_backward_cue_text_edge() {
    let fwd = CueRules::new()
        .with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0)
        .with_terminator("but");
    let back = CueRules::new().with_cue("not", CueKind::Negation, Direction::Backward, 3, 1.0);
    let cases: [(&CueRules, &str, &str, &str); 5] = [
        (&fwd, "stop not", "cues.scope.empty", "edge of the text"),
        (&fwd, "stop not.", "cues.scope.empty", "sentence-end"),
        (&fwd, "not but yes", "cues.scope.empty", "terminator"),
        (&back, "ok. not", "cues.scope.empty", "sentence-end"),
        (
            &back,
            "not here",
            "cues.scope.text_edge",
            "no tokens before the cue",
        ),
    ];
    for (rules, text, rule, why) in cases {
        let r = cues(text, rules);
        assert_eq!(r.len(), 1, "{text}");
        assert_eq!(r[0].value.scope, None, "{text}");
        let last = r[0].reasons.last().unwrap();
        assert_eq!(last.rule, rule, "{text}");
        assert!(last.note.contains(why), "{text}: {}", last.note);
        assert_eq!(last.span, None, "{text}");
    }
}

#[test]
fn text_edge_is_the_reason_of_a_non_empty_scope_that_reaches_the_edge() {
    let fwd = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 5, 1.0);
    let r = cues("not very good", &fwd);
    assert_eq!(r[0].reasons.last().unwrap().rule, "cues.scope.text_edge");
    assert!(r[0].value.scope.is_some());
}

fn pack(files: &[(&str, &str)]) -> Pack {
    let m = Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: "cues".into(),
        schema: SCHEMA_VERSION,
        lang: None,
        provenance: Provenance {
            source: "test".into(),
            licence: "MIT".into(),
            credit: "t".into(),
            url: None,
            retrieved: None,
        },
        files: files
            .iter()
            .map(|(n, b)| FileEntry {
                name: (*n).into(),
                sha256: Sha256Hex::parse(&sha256_hex(b.as_bytes())).unwrap(),
            })
            .collect(),
    };
    let data: HashMap<String, Vec<u8>> = files
        .iter()
        .map(|(n, b)| ((*n).to_string(), b.as_bytes().to_vec()))
        .collect();
    Pack::from_parts(m, data).unwrap()
}

#[test]
fn terminator_and_end_cells_are_not_trimmed_but_cue_and_pseudo_phrases_are_split_on_spaces() {
    let text = "not good but fine";
    let scope = |term: &str| {
        let r = CueRules::from_pack(&pack(&[
            ("cues.tsv", "not\tnegation\tforward\t5\t1\n"),
            ("terminators.tsv", term),
        ]))
        .unwrap();
        let v = cues(text, &r);
        v[0].value.scope.map(|s| s.slice(text).unwrap().to_string())
    };
    assert_eq!(scope("but\n").as_deref(), Some("good"));
    // a padded terminator is stored as written and never equals the token `but`
    assert_eq!(scope(" but\n").as_deref(), Some("good but fine"));
    assert_eq!(scope("but \n").as_deref(), Some("good but fine"));
    // a padded cue phrase is split into words, so the padding does not matter
    let r =
        CueRules::from_pack(&pack(&[("cues.tsv", " not \tnegation\tforward\t5\t1\n")])).unwrap();
    assert_eq!(cues(text, &r).len(), 1);
}
