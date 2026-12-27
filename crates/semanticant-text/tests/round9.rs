#![allow(missing_docs)]
//! README sentences added after reader trial round 9 (see docs/FRESH-EYES-ROUND-9.md).
use semanticant_text::*;

fn is_send_sync<T: Send + Sync>() {}

#[test]
fn the_public_types_are_send_and_sync() {
    is_send_sync::<UaxSegmenter>();
    is_send_sync::<Token>();
    is_send_sync::<Normalised>();
    is_send_sync::<FoldRules>();
    is_send_sync::<AbbreviationSet>();
}

#[test]
fn fold_rules_new_equals_default_and_does_not_strip_marks() {
    assert_eq!(FoldRules::new(), FoldRules::default());
    assert_eq!(FoldRules::default(), FoldRules::new().strip_marks(false));
    // decomposed e + combining acute: kept by the default, dropped once strip_marks(true) is asked for
    let decomposed = "e\u{301}";
    assert_eq!(fold(decomposed, &FoldRules::default()), decomposed);
    assert_eq!(fold(decomposed, &FoldRules::new().strip_marks(true)), "e");
}

#[test]
fn an_abbreviation_with_nothing_after_it_is_not_merged_and_tokens_ignore_the_set() {
    let lang = semanticant_core::LangTag::parse("en").unwrap();
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["U.S"]));
    let rules = |t: &str| -> Vec<&'static str> {
        seg.sentences(t, &lang)
            .iter()
            .flat_map(|v| v.reasons.iter().map(|r| r.rule))
            .collect()
    };
    assert_eq!(rules("I live in the U.S."), vec!["text.sentence.uax29"]);
    assert_eq!(
        rules("I live in the U.S. It is big."),
        vec!["text.sentence.abbreviation"]
    );
    let t = "I live in the U.S. It is big.";
    assert_eq!(seg.tokens(t, &lang), UaxSegmenter::new().tokens(t, &lang));
}
