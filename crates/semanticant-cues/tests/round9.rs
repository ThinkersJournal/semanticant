#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::{LangTag, Verdict};
use semanticant_cues::*;
use semanticant_text::{Segmenter, UaxSegmenter};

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
