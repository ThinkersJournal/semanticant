#![allow(missing_docs)]
//! API-level tests for `semanticant-cues`: error paths and boundaries first, then documented behaviour.
use semanticant_core::pack::{FileEntry, Manifest, SCHEMA_VERSION, Sha256Hex};
use semanticant_core::{LangTag, Provenance, Span, Verdict};
use semanticant_cues::*;
use semanticant_pack::{Pack, sha256_hex};
use semanticant_text::{Segmenter, UaxSegmenter};
use std::collections::{HashMap, HashSet};

// ---------- helpers (copied: integration tests cannot share code) ----------

fn pack(kind: &str, files: &[(&str, &str)]) -> Pack {
    let m = Manifest {
        name: "t".into(),
        version: "1".into(),
        kind: kind.into(),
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

fn cues(text: &str, rules: &CueRules) -> Vec<Verdict<Cue>> {
    let toks = UaxSegmenter::new().tokens(text, &LangTag::parse("und").unwrap());
    find_cues(&toks, rules)
}

fn rules_of(v: &Verdict<Cue>) -> Vec<&'static str> {
    v.reasons.iter().map(|r| r.rule).collect()
}

fn scope_text(text: &str, v: &Verdict<Cue>) -> Option<String> {
    v.value.scope.map(|s| s.slice(text).unwrap().to_string())
}

fn bad_row(row: &str) -> CueError {
    CueRules::from_pack(&pack("cues", &[("cues.tsv", row)])).unwrap_err()
}

// ---------- error paths: CueError and CueRules::from_pack ----------

#[test]
fn a_wrong_pack_kind_is_reported_with_the_kind_found() {
    let e = CueRules::from_pack(&pack(
        "units",
        &[("cues.tsv", "not\tnegation\tforward\t3\t1\n")],
    ))
    .unwrap_err();
    assert_eq!(e, CueError::WrongKind("units".to_string()));
    assert_eq!(e.to_string(), "pack kind is \"units\", want \"cues\"");
}

#[test]
fn a_pack_without_cues_tsv_is_reported_missing() {
    let e = CueRules::from_pack(&pack("cues", &[("terminators.tsv", "but\n")])).unwrap_err();
    assert_eq!(e, CueError::MissingFile("cues.tsv"));
    assert_eq!(e.to_string(), "pack does not list cues.tsv");
}

#[test]
fn the_kind_is_checked_before_the_files() {
    let e = CueRules::from_pack(&pack("other", &[("x.tsv", "a")])).unwrap_err();
    assert_eq!(e, CueError::WrongKind("other".to_string()));
}

#[test]
fn a_row_with_four_columns_is_a_bad_row_one() {
    let e = bad_row("not\tnegation\tforward\t3\n");
    assert_eq!(e, CueError::BadRow("cues.tsv", 1, "want 5 columns"));
    assert_eq!(e.to_string(), "cues.tsv: data row 1: want 5 columns");
}

#[test]
fn a_row_with_six_columns_is_a_bad_row() {
    let e = bad_row("not\tnegation\tforward\t3\t1\textra\n");
    assert_eq!(e, CueError::BadRow("cues.tsv", 1, "want 5 columns"));
}

#[test]
fn the_row_number_is_one_based_and_counts_good_rows() {
    let e = bad_row("not\tnegation\tforward\t3\t1\nno\tnegation\tsideways\t3\t1\n");
    assert_eq!(
        e,
        CueError::BadRow("cues.tsv", 2, "direction must be forward, backward or none")
    );
    assert_eq!(
        e.to_string(),
        "cues.tsv: data row 2: direction must be forward, backward or none"
    );
}

#[test]
fn a_zero_window_in_a_pack_is_rejected() {
    assert_eq!(
        bad_row("not\tnegation\tforward\t0\t1\n"),
        CueError::BadRow("cues.tsv", 1, "window must be a whole number >= 1")
    );
}

#[test]
fn a_negative_or_fractional_window_in_a_pack_is_rejected() {
    let want = CueError::BadRow("cues.tsv", 1, "window must be a whole number >= 1");
    assert_eq!(bad_row("not\tnegation\tforward\t-1\t1\n"), want);
    assert_eq!(bad_row("not\tnegation\tforward\t2.5\t1\n"), want);
}

#[test]
fn a_strength_outside_zero_to_one_in_a_pack_is_rejected() {
    let want = CueError::BadRow("cues.tsv", 1, "strength must be 0..=1");
    assert_eq!(bad_row("not\tnegation\tforward\t3\t1.5\n"), want);
    assert_eq!(bad_row("not\tnegation\tforward\t3\t-0.5\n"), want);
    assert_eq!(bad_row("not\tnegation\tforward\t3\tabc\n"), want);
    assert_eq!(bad_row("not\tnegation\tforward\t3\tNaN\n"), want);
}

#[test]
fn the_direction_is_checked_before_the_window_and_the_window_before_the_strength() {
    assert_eq!(
        bad_row("not\tnegation\tupward\t0\t9\n"),
        CueError::BadRow("cues.tsv", 1, "direction must be forward, backward or none")
    );
    assert_eq!(
        bad_row("not\tnegation\tforward\t0\t9\n"),
        CueError::BadRow("cues.tsv", 1, "window must be a whole number >= 1")
    );
}

#[test]
fn a_blank_phrase_in_a_pack_is_a_bad_row() {
    let e = bad_row(" \tnegation\tforward\t3\t1\n");
    assert!(matches!(e, CueError::BadRow("cues.tsv", 1, _)), "{e:?}");
    assert!(e.to_string().starts_with("cues.tsv: data row 1: "));
}

#[test]
fn cue_error_is_a_std_error_and_clones_equal() {
    let e = CueError::MissingFile("cues.tsv");
    let dynamic: &dyn std::error::Error = &e;
    assert_eq!(dynamic.to_string(), "pack does not list cues.tsv");
    assert_eq!(e.clone(), e);
    assert_ne!(e, CueError::WrongKind("cues.tsv".to_string()));
    assert_ne!(
        CueError::BadRow("cues.tsv", 1, "a"),
        CueError::BadRow("cues.tsv", 2, "a")
    );
}

// ---------- boundaries of find_cues ----------

#[test]
fn an_empty_token_list_has_no_cues() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    assert!(find_cues(&[], &rules).is_empty());
}

#[test]
fn whitespace_only_text_has_no_cues() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    assert!(cues("   \t  ", &rules).is_empty());
}

#[test]
fn a_forward_cue_at_the_very_end_has_an_empty_scope() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    let t = "stop not";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.scope, None);
    assert_eq!(r[0].value.span.slice(t), Some("not"));
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.empty"]);
}

#[test]
fn a_forward_cue_right_before_a_sentence_end_has_an_empty_scope() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    let r = cues("stop not.", &rules);
    assert_eq!(r[0].value.scope, None);
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.empty"]);
}

#[test]
fn a_forward_cue_right_before_a_terminator_has_an_empty_scope() {
    let rules = CueRules::new()
        .with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0)
        .with_terminator("but");
    let r = cues("not but yes", &rules);
    assert_eq!(r[0].value.scope, None);
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.empty"]);
}

#[test]
fn a_forward_cue_at_the_very_start_scopes_the_following_tokens() {
    let rules = CueRules::new().with_cue("never", CueKind::Negation, Direction::Forward, 5, 1.0);
    let t = "never go home";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.span.start(), 0);
    assert_eq!(r[0].value.span.end(), 5);
    assert_eq!(scope_text(t, &r[0]), Some("go home".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
}

#[test]
fn a_backward_scope_running_to_the_start_of_the_text() {
    let rules = CueRules::new().with_cue("gone", CueKind::Negation, Direction::Backward, 5, 1.0);
    let t = "tumour is gone";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("tumour is".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
}

#[test]
fn a_backward_cue_as_the_first_token_has_no_scope_and_the_edge_reason() {
    let rules = CueRules::new().with_cue("gone", CueKind::Negation, Direction::Backward, 5, 1.0);
    let r = cues("gone now", &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.scope, None);
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
    assert_eq!(
        r[0].reasons[1].span, None,
        "the edge reason carries no span"
    );
}

#[test]
fn a_backward_scope_is_cut_by_a_terminator() {
    let rules = CueRules::new()
        .with_cue("gone", CueKind::Negation, Direction::Backward, 5, 1.0)
        .with_terminator("but");
    let t = "fever but cough gone";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("cough".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.terminator"]
    );
}

#[test]
fn a_backward_scope_is_cut_by_a_sentence_end() {
    let rules = CueRules::new().with_cue("gone", CueKind::Negation, Direction::Backward, 5, 1.0);
    let t = "Fine. cough gone";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("cough".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.sentence_end"]
    );
}

#[test]
fn a_backward_scope_is_cut_by_the_window() {
    let rules = CueRules::new().with_cue("gone", CueKind::Negation, Direction::Backward, 2, 1.0);
    let t = "a b c d gone";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("c d".to_string()));
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.window"]);
}

#[test]
fn a_terminator_closes_the_scope_before_the_window_does() {
    let rules = CueRules::new()
        .with_cue("never", CueKind::Negation, Direction::Forward, 1, 1.0)
        .with_terminator("but");
    let t = "never go but stay";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("go".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.terminator"]
    );
}

#[test]
fn the_scope_reason_carries_the_scope_span() {
    let rules = CueRules::new()
        .with_cue("never", CueKind::Negation, Direction::Forward, 1, 1.0)
        .with_terminator("but");
    let t = "never go but stay";
    let r = cues(t, &rules);
    let scope = r[0].value.scope.unwrap();
    assert_eq!(
        r[0].reasons[1].span,
        Some(semanticant_core::ByteRange::from(scope))
    );
    assert_eq!(
        r[0].reasons[0].span,
        Some(semanticant_core::ByteRange::from(r[0].value.span))
    );
}

#[test]
fn a_terminator_is_matched_case_insensitively() {
    let rules = CueRules::new()
        .with_cue("never", CueKind::Negation, Direction::Forward, 5, 1.0)
        .with_terminator("BuT");
    let t = "never go But stay";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("go".to_string()));
}

#[test]
fn a_scope_running_to_the_end_of_the_text_reports_the_text_edge() {
    let rules = CueRules::new().with_cue("never", CueKind::Negation, Direction::Forward, 9, 1.0);
    let t = "we never go there";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("go there".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
}

#[test]
fn a_multi_word_cue_cut_short_by_the_end_of_the_text_does_not_match() {
    let rules = CueRules::new().with_cue(
        "no evidence of",
        CueKind::Negation,
        Direction::Forward,
        4,
        1.0,
    );
    assert!(cues("no evidence", &rules).is_empty());
    assert!(cues("evidence of", &rules).is_empty());
    assert_eq!(cues("no evidence of", &rules).len(), 1);
}

#[test]
fn a_cue_wholly_inside_a_longer_word_does_not_match() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    assert!(cues("nothing notable", &rules).is_empty());
}

// ---------- sentence ends ----------

#[test]
fn with_ends_replaces_the_default_sentence_ends() {
    let rules = CueRules::new()
        .with_cue("not", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_ends(&["|"]);
    let t = "not good. really";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("good. really".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
}

#[test]
fn a_custom_sentence_end_word_is_matched_exactly_not_case_folded() {
    let rules = CueRules::new()
        .with_cue("not", CueKind::Negation, Direction::Forward, 5, 1.0)
        .with_ends(&["STOP"]);
    let t = "not go STOP now";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("go".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.sentence_end"]
    );
    let t2 = "not go stop now";
    let r2 = cues(t2, &rules);
    assert_eq!(scope_text(t2, &r2[0]), Some("go stop now".to_string()));
}

#[test]
fn the_default_ends_stop_at_exclamation_question_and_semicolon() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 5, 1.0);
    for t in [
        "not go! more",
        "not go? more",
        "not go; more",
        "not go. more",
    ] {
        let r = cues(t, &rules);
        assert_eq!(scope_text(t, &r[0]), Some("go".to_string()), "{t}");
        assert_eq!(
            rules_of(&r[0]),
            vec!["cues.cue.match", "cues.scope.sentence_end"],
            "{t}"
        );
    }
}

#[test]
fn each_sentence_gets_its_own_cue_and_scope() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 5, 1.0);
    let t = "Do not go. Do not stay.";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 2);
    assert_eq!(scope_text(t, &r[0]), Some("go".to_string()));
    assert_eq!(scope_text(t, &r[1]), Some("stay".to_string()));
}

// ---------- pseudo-cues ----------

#[test]
fn a_pseudo_cue_suppresses_but_keeps_the_scope_and_the_reasons_in_order() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("no increase");
    let t = "There is no increase in pain.";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert!(r[0].value.suppressed);
    assert_eq!(scope_text(t, &r[0]), Some("increase in pain".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec![
            "cues.cue.match",
            "cues.cue.suppressed_pseudo",
            "cues.scope.sentence_end"
        ]
    );
    let b = r[0].reasons[1].span.unwrap();
    assert_eq!(t.get(b.start()..b.end()), Some("no increase"));
}

#[test]
fn a_pseudo_phrase_starting_before_the_cue_suppresses_it() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("sign of no change");
    let t = "sign of no change";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert!(r[0].value.suppressed);
    assert_eq!(r[0].value.span.slice(t), Some("no"));
    assert_eq!(
        {
            let b = r[0].reasons[1].span.unwrap();
            t.get(b.start()..b.end())
        },
        Some("sign of no change")
    );
}

#[test]
fn a_pseudo_phrase_shorter_than_the_cue_does_not_suppress_it() {
    // The pseudo phrase must wholly contain the cue: "no" at the start covers only the first word of "no evidence".
    let rules = CueRules::new()
        .with_cue("no evidence", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("no");
    let t = "no evidence of harm";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.span.slice(t), Some("no evidence"));
    assert!(!r[0].value.suppressed);
    assert_eq!(
        r[0].reasons.len(),
        2,
        "the match and the scope; no pseudo reason"
    );
}

#[test]
fn a_pseudo_phrase_is_case_insensitive() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("NO Increase");
    let r = cues("There is No INCREASE here", &rules);
    assert!(r[0].value.suppressed);
}

#[test]
fn a_blank_pseudo_phrase_is_ignored() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("   ");
    let r = cues("no increase", &rules);
    assert!(!r[0].value.suppressed);
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.text_edge"]
    );
}

#[test]
fn an_unrelated_pseudo_phrase_suppresses_nothing() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 4, 1.0)
        .with_pseudo("not only");
    let r = cues("no increase", &rules);
    assert!(!r[0].value.suppressed);
}

// ---------- CueRules builder ----------

#[test]
fn a_blank_cue_phrase_is_ignored() {
    let rules = CueRules::new().with_cue("   ", CueKind::Hedge, Direction::None, 1, 1.0);
    assert!(cues("anything at all", &rules).is_empty());
}

#[test]
fn a_cue_phrase_is_lowercased_and_matches_any_case_in_the_text() {
    let rules = CueRules::new().with_cue("RULED Out", CueKind::Negation, Direction::None, 1, 1.0);
    let t = "it was Ruled OUT";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.span.slice(t), Some("Ruled OUT"));
}

#[test]
fn strength_is_clamped_to_zero_and_one_and_kept_inside() {
    let rules = CueRules::new()
        .with_cue("low", CueKind::Hedge, Direction::None, 1, -3.0)
        .with_cue("mid", CueKind::Hedge, Direction::None, 1, 0.25)
        .with_cue("high", CueKind::Hedge, Direction::None, 1, 7.5);
    let r = cues("low mid high", &rules);
    let s: Vec<f32> = r.iter().map(|v| v.value.strength).collect();
    assert_eq!(s, vec![0.0, 0.25, 1.0]);
}

#[test]
fn a_zero_window_is_raised_to_one_token() {
    let rules = CueRules::new().with_cue("never", CueKind::Negation, Direction::Forward, 0, 1.0);
    let t = "never one two three";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("one".to_string()));
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.window"]);
}

#[test]
fn the_default_rules_equal_new_and_clone_behaves_the_same() {
    let base = CueRules::default().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    let copy = base.clone();
    let t = "do not go.";
    let a = cues(t, &base);
    let b = cues(t, &copy);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].value, b[0].value);
    assert_eq!(scope_text(t, &a[0]), Some("go".to_string()));
    assert_eq!(
        rules_of(&a[0]),
        vec!["cues.cue.match", "cues.scope.sentence_end"]
    );
}

#[test]
fn rules_with_no_cues_find_nothing() {
    assert!(cues("not never no", &CueRules::new()).is_empty());
}

// ---------- the Direction::None cue ----------

#[test]
fn a_direction_none_cue_has_no_scope_and_only_the_match_reason() {
    let rules = CueRules::new().with_cue("indeed", CueKind::Hedge, Direction::None, 3, 0.4);
    let t = "it is indeed so";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.scope, None);
    assert_eq!(r[0].value.strength, 0.4);
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match"]);
}

#[test]
fn direction_values_compare_and_copy() {
    let d = Direction::Forward;
    let e = d;
    assert_eq!(d, e);
    assert_ne!(Direction::Forward, Direction::Backward);
    assert_ne!(Direction::Backward, Direction::None);
    assert_eq!(format!("{:?}", Direction::None), "None");
}

// ---------- CueKind ----------

#[test]
fn cue_kind_values_compare_hash_and_debug() {
    assert_eq!(CueKind::Negation, CueKind::Negation);
    assert_ne!(CueKind::Negation, CueKind::Hedge);
    assert_ne!(CueKind::Other("a".into()), CueKind::Other("b".into()));
    assert_eq!(CueKind::Other("a".into()), CueKind::Other("a".into()));
    let set: HashSet<CueKind> = [
        CueKind::Negation,
        CueKind::Negation,
        CueKind::Modality,
        CueKind::Other("x".into()),
    ]
    .into_iter()
    .collect();
    assert_eq!(set.len(), 3);
    assert_eq!(format!("{:?}", CueKind::Hedge), "Hedge");
    assert_eq!(format!("{:?}", CueKind::Other("x".into())), "Other(\"x\")");
}

#[test]
fn pack_kind_words_are_trimmed_lowercased_and_unknown_ones_kept_as_other() {
    let rules = CueRules::from_pack(&pack(
        "cues",
        &[(
            "cues.tsv",
            "aa\tNegation\tnone\t1\t1\nbb\t HEDGE \tnone\t1\t1\ncc\tModality\tnone\t1\t1\ndd\tFoo\tnone\t1\t1\n",
        )],
    ))
    .unwrap();
    let r = cues("aa bb cc dd", &rules);
    let kinds: Vec<CueKind> = r.iter().map(|v| v.value.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            CueKind::Negation,
            CueKind::Hedge,
            CueKind::Modality,
            CueKind::Other("foo".to_string())
        ]
    );
}

// ---------- from_pack: optional files and values ----------

#[test]
fn a_pack_with_only_cues_tsv_loads_with_default_ends() {
    let rules = CueRules::from_pack(&pack(
        "cues",
        &[("cues.tsv", "not\tnegation\tbackward\t4\t0.9\n")],
    ))
    .unwrap();
    let t = "good. fine not";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.strength, 0.9);
    assert_eq!(scope_text(t, &r[0]), Some("fine".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.sentence_end"]
    );
}

#[test]
fn a_pack_with_no_data_rows_loads_empty_rules() {
    let rules = CueRules::from_pack(&pack("cues", &[("cues.tsv", "")])).unwrap();
    assert!(cues("not never no", &rules).is_empty());
}

#[test]
fn a_pack_terminator_pseudo_and_ends_files_are_applied() {
    let rules = CueRules::from_pack(&pack(
        "cues",
        &[
            ("cues.tsv", "not\tnegation\tforward\t5\t1\n"),
            ("terminators.tsv", "However\n"),
            ("pseudo.tsv", "NOT ONLY\n"),
            ("ends.tsv", "END\n"),
        ],
    ))
    .unwrap();
    let t = "not go HOWEVER stay";
    let r = cues(t, &rules);
    assert_eq!(scope_text(t, &r[0]), Some("go".to_string()));
    assert_eq!(
        rules_of(&r[0]),
        vec!["cues.cue.match", "cues.scope.terminator"]
    );
    let t2 = "not only this";
    assert!(cues(t2, &rules)[0].value.suppressed);
    // ends.tsv replaced the defaults: "." is inside the scope, END closes it
    let t3 = "not go. stay END more";
    let r3 = cues(t3, &rules);
    assert_eq!(scope_text(t3, &r3[0]), Some("go. stay".to_string()));
    assert_eq!(
        rules_of(&r3[0]),
        vec!["cues.cue.match", "cues.scope.sentence_end"]
    );
}

// ---------- matching ----------

#[test]
fn the_longest_phrase_wins_and_consumes_the_shorter_one() {
    let rules = CueRules::new()
        .with_cue("no", CueKind::Negation, Direction::Forward, 2, 1.0)
        .with_cue("no way", CueKind::Negation, Direction::Forward, 2, 0.5);
    let t = "it is no way back";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].value.span.slice(t), Some("no way"));
    assert_eq!(r[0].value.strength, 0.5);
    assert_eq!(scope_text(t, &r[0]), Some("back".to_string()));
}

#[test]
fn adjacent_cues_each_get_a_scope_that_may_contain_the_other_cue() {
    let rules = CueRules::new().with_cue("not", CueKind::Negation, Direction::Forward, 3, 1.0);
    let t = "not not good";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 2);
    assert_eq!(scope_text(t, &r[0]), Some("not good".to_string()));
    assert_eq!(scope_text(t, &r[1]), Some("good".to_string()));
    assert_eq!(r[0].value.span.start(), 0);
    assert_eq!(r[1].value.span.start(), 4);
}

// ---------- the Cue type ----------

#[test]
fn cue_is_a_plain_clonable_comparable_value() {
    let a = Cue {
        kind: CueKind::Hedge,
        span: Span::new(0, 3).unwrap(),
        scope: None,
        strength: 0.5,
        suppressed: false,
    };
    let mut b = a.clone();
    assert_eq!(a, b);
    b.suppressed = true;
    assert_ne!(a, b);
    assert!(format!("{a:?}").contains("Hedge"));
}

#[test]
fn a_found_cue_has_the_documented_fields() {
    let rules = CueRules::new().with_cue("probably", CueKind::Hedge, Direction::Forward, 2, 0.7);
    let t = "It is probably fine today later";
    let r = cues(t, &rules);
    assert_eq!(r.len(), 1);
    let c = &r[0].value;
    assert_eq!(c.kind, CueKind::Hedge);
    assert_eq!(c.span.slice(t), Some("probably"));
    assert_eq!(c.scope.unwrap().slice(t), Some("fine today"));
    assert_eq!(c.strength, 0.7);
    assert!(!c.suppressed);
    assert_eq!(rules_of(&r[0]), vec!["cues.cue.match", "cues.scope.window"]);
}

#[test]
fn cue_errors_display_names_their_payload() {
    assert_eq!(
        CueError::WrongKind("units".to_string()).to_string(),
        "pack kind is \"units\", want \"cues\""
    );
    assert_eq!(
        CueError::MissingFile("cues.tsv").to_string(),
        "pack does not list cues.tsv"
    );
    assert_eq!(
        CueError::BadRow("cues.tsv", 2, "want 5 columns").to_string(),
        "cues.tsv: data row 2: want 5 columns"
    );
}

#[test]
fn with_cue_turns_a_nan_strength_into_zero() {
    for (given, want) in [(f32::NAN, 0.0), (0.5, 0.5), (2.0, 1.0), (-1.0, 0.0)] {
        let r = CueRules::new().with_cue("no", CueKind::Negation, Direction::Forward, 5, given);
        assert_eq!(cues("no fever", &r)[0].value.strength, want, "{given}");
    }
}
