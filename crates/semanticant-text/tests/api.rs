#![allow(missing_docs)]
//! API-surface tests for semanticant-text: error paths and boundaries first, then documented behaviour.
use semanticant_core::{LangTag, Span};
use semanticant_text::*;

fn en() -> LangTag {
    LangTag::parse("en").unwrap()
}
fn de() -> LangTag {
    LangTag::parse("de").unwrap()
}
fn sp(a: usize, b: usize) -> Span {
    Span::new(a, b).unwrap()
}
fn sents(seg: &UaxSegmenter, text: &str) -> Vec<String> {
    seg.sentences(text, &en())
        .into_iter()
        .map(|v| v.value.slice(text).unwrap().to_string())
        .collect()
}
fn non_ws(seg: &UaxSegmenter, text: &str) -> Vec<(String, TokenKind)> {
    seg.tokens(text, &en())
        .into_iter()
        .filter(|t| t.kind != TokenKind::Whitespace)
        .map(|t| (t.text, t.kind))
        .collect()
}

// ---------------------------------------------------------------- error paths and boundaries

#[test]
fn original_span_rejects_empty_and_out_of_range_spans() {
    let n = normalise("ab", NormForm::Nfc);
    // end == text.len() is the last valid end
    assert_eq!(n.original_span(sp(0, 2)), Some(sp(0, 2)));
    assert_eq!(n.original_span(sp(1, 2)), Some(sp(1, 2)));
    // one past the end is rejected
    assert_eq!(n.original_span(sp(0, 3)), None);
    assert_eq!(n.original_span(sp(2, 3)), None);
    // empty spans are rejected wherever they sit
    assert_eq!(n.original_span(sp(0, 0)), None);
    assert_eq!(n.original_span(sp(1, 1)), None);
    assert_eq!(n.original_span(sp(2, 2)), None);
    assert_eq!(n.original_span(sp(3, 3)), None);
}

#[test]
fn normalise_empty_text_has_no_addressable_span() {
    for form in [NormForm::Nfc, NormForm::Nfd, NormForm::Nfkc, NormForm::Nfkd] {
        let n = normalise("", form);
        assert_eq!(n.text, "");
        assert_eq!(n.original_span(sp(0, 0)), None);
        assert_eq!(n.original_span(sp(0, 1)), None);
    }
}

#[test]
fn fold_empty_text_is_empty_under_every_rule_set() {
    assert_eq!(fold("", &FoldRules::new()), "");
    assert_eq!(fold("", &FoldRules::new().strip_marks(true)), "");
    assert_eq!(fold("", &FoldRules::new().with_override('a', "b")), "");
}

#[test]
fn tokens_and_sentences_of_empty_or_blank_text_are_empty_or_whitespace_only() {
    let seg = UaxSegmenter::new();
    assert!(seg.tokens("", &en()).is_empty());
    assert!(seg.sentences("", &en()).is_empty());
    assert!(seg.sentences("\t", &en()).is_empty());
    assert!(seg.sentences(" \n ", &en()).is_empty());
    let t = seg.tokens(" ", &en());
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].span, sp(0, 1));
    assert_eq!(t[0].text, " ");
    assert_eq!(t[0].kind, TokenKind::Whitespace);
}

#[test]
fn abbreviation_set_drops_blank_and_dot_only_entries() {
    let empty = AbbreviationSet::new();
    assert_eq!(AbbreviationSet::from_entries(Vec::<&str>::new()), empty);
    assert_eq!(AbbreviationSet::from_entries([""]), empty);
    assert_eq!(AbbreviationSet::from_entries(["."]), empty);
    assert_eq!(AbbreviationSet::from_entries(["...", "", "."]), empty);
}

#[test]
fn empty_abbreviation_set_changes_nothing() {
    let pure = UaxSegmenter::new();
    let with_empty = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries([""]));
    let text = "Dr. Who is here.";
    assert_eq!(sents(&pure, text), vec!["Dr.", "Who is here."]);
    assert_eq!(sents(&with_empty, text), sents(&pure, text));
}

#[test]
fn abbreviation_is_not_matched_without_a_trailing_dot() {
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["dr"]));
    // "?" ends the first sentence, and only "." can mark an abbreviation
    assert_eq!(
        sents(&seg, "Is it Dr? Who is here."),
        vec!["Is it Dr?", "Who is here."]
    );
}

#[test]
fn unlisted_abbreviation_does_not_merge() {
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["mr"]));
    assert_eq!(sents(&seg, "Dr. Who is here."), vec!["Dr.", "Who is here."]);
}

// ---------------------------------------------------------------- FoldRules and fold

#[test]
fn fold_rules_equality_reflects_overrides_and_strip_flag() {
    assert_eq!(FoldRules::new(), FoldRules::default());
    assert_ne!(FoldRules::new(), FoldRules::new().strip_marks(true));
    assert_eq!(
        FoldRules::new().strip_marks(true).strip_marks(false),
        FoldRules::new()
    );
    assert_ne!(FoldRules::new(), FoldRules::new().with_override('a', "b"));
    assert_eq!(
        FoldRules::new().with_override('a', "b"),
        FoldRules::new().with_override('a', "b")
    );
    let cloned = FoldRules::new().with_override('a', "b").clone();
    assert_eq!(cloned, FoldRules::new().with_override('a', "b"));
}

#[test]
fn fold_lowercases_ascii_and_leaves_lowercase_alone() {
    let r = FoldRules::new();
    assert_eq!(fold("ABC xyz 123", &r), "abc xyz 123");
    assert_eq!(fold("already lower", &r), "already lower");
}

#[test]
fn fold_full_folding_extras_include_capital_sharp_s_and_capital_sigma() {
    let r = FoldRules::new();
    assert_eq!(fold("\u{1e9e}", &r), "ss");
    assert_eq!(fold("\u{df}", &r), "ss");
    assert_eq!(fold("\u{3a3}", &r), "\u{3c3}");
    assert_eq!(fold("\u{3c2}", &r), "\u{3c3}");
    assert_eq!(fold("\u{17f}", &r), "s");
}

#[test]
fn fold_dotted_capital_i_lowercases_to_i_plus_combining_dot_without_override() {
    let r = FoldRules::new();
    assert_eq!(fold("\u{130}", &r), "i\u{307}");
}

#[test]
fn fold_override_with_empty_replacement_deletes_the_char() {
    let r = FoldRules::new().with_override('a', "");
    assert_eq!(fold("banana", &r), "bnn");
}

#[test]
fn fold_override_replacement_is_not_lowercased_and_beats_the_default_fold() {
    let r = FoldRules::new().with_override('\u{df}', "B");
    assert_eq!(fold("\u{df}", &r), "B");
    let r = FoldRules::new().with_override('A', "x");
    assert_eq!(fold("AaA", &r), "xax");
}

#[test]
fn fold_override_matches_the_source_char_not_its_lowercase() {
    // only 'æ' is overridden; 'Æ' takes the default fold to 'æ' and is not re-examined
    let r = FoldRules::new().with_override('\u{e6}', "ae");
    assert_eq!(fold("\u{e6}", &r), "ae");
    assert_eq!(fold("\u{c6}", &r), "\u{e6}");
}

#[test]
fn fold_later_override_for_same_char_replaces_earlier() {
    let r = FoldRules::new()
        .with_override('a', "1")
        .with_override('a', "2");
    assert_eq!(fold("a", &r), "2");
}

#[test]
fn fold_strip_marks_only_when_asked() {
    let keep = FoldRules::new();
    let strip = FoldRules::new().strip_marks(true);
    assert_eq!(fold("\u{c4}", &keep), "\u{e4}");
    assert_eq!(fold("\u{c4}", &strip), "a");
    // decomposed input: marks stay without strip, go with strip
    assert_eq!(fold("E\u{301}", &keep), "e\u{301}");
    assert_eq!(fold("E\u{301}", &strip), "e");
    // switching strip off again restores mark-keeping
    let off = FoldRules::new().strip_marks(true).strip_marks(false);
    assert_eq!(fold("\u{c4}", &off), "\u{e4}");
}

#[test]
fn fold_strip_marks_recomposes_unmarked_text_to_nfc() {
    let strip = FoldRules::new().strip_marks(true);
    // Hangul syllable decomposes to jamo (not marks) and is recomposed
    assert_eq!(fold("\u{d55c}", &strip), "\u{d55c}");
}

#[test]
fn fold_strip_marks_dotted_capital_i_becomes_plain_i() {
    let strip = FoldRules::new().strip_marks(true);
    assert_eq!(fold("\u{130}", &strip), "i");
}

#[test]
fn fold_override_with_strip_marks_sees_decomposed_chars() {
    // an override on the composed letter is looked up before marks are stripped...
    let on_accented = FoldRules::new()
        .with_override('\u{e9}', "X")
        .strip_marks(true);
    assert_eq!(fold("\u{e9}", &on_accented), "X");
    assert_eq!(fold("e\u{301}", &on_accented), "X");
    // ...and one on the base letter applies after stripping
    let on_base = FoldRules::new().with_override('e', "X").strip_marks(true);
    assert_eq!(fold("\u{e9}", &on_base), "X");
}

#[test]
fn fold_is_idempotent_on_plain_rules() {
    let r = FoldRules::new();
    let once = fold("Stra\u{df}e \u{3a3}\u{3c2} \u{17f}", &r);
    assert_eq!(fold(&once, &r), once);
}

// ---------------------------------------------------------------- NormForm, Normalised, normalise

#[test]
fn norm_form_is_copy_eq_and_debuggable() {
    let a = NormForm::Nfkc;
    let b = a; // Copy
    assert_eq!(a, b);
    assert_ne!(NormForm::Nfc, NormForm::Nfd);
    assert_ne!(NormForm::Nfkc, NormForm::Nfkd);
    assert_eq!(format!("{:?}", NormForm::Nfc), "Nfc");
    assert_eq!(format!("{:?}", NormForm::Nfd), "Nfd");
    assert_eq!(format!("{:?}", NormForm::Nfkc), "Nfkc");
    assert_eq!(format!("{:?}", NormForm::Nfkd), "Nfkd");
}

#[test]
fn normalise_each_form_on_compatibility_characters() {
    // circled digit one, fullwidth A
    assert_eq!(normalise("\u{2460}", NormForm::Nfc).text, "\u{2460}");
    assert_eq!(normalise("\u{2460}", NormForm::Nfd).text, "\u{2460}");
    assert_eq!(normalise("\u{2460}", NormForm::Nfkc).text, "1");
    assert_eq!(normalise("\u{2460}", NormForm::Nfkd).text, "1");
    assert_eq!(normalise("\u{ff21}", NormForm::Nfkc).text, "A");
    assert_eq!(normalise("\u{ff21}", NormForm::Nfc).text, "\u{ff21}");
}

#[test]
fn normalise_nfc_composes_and_nfkd_decomposes_with_offsets() {
    let c = normalise("e\u{301}", NormForm::Nfc);
    assert_eq!(c.text, "\u{e9}");
    assert_eq!(c.original_span(sp(0, 2)), Some(sp(0, 3)));
    let d = normalise("\u{e9}\u{fb01}", NormForm::Nfkd);
    assert_eq!(d.text, "e\u{301}fi");
    // output "e"(0..1) U+0301(1..3) "fi"(3..5); original "é"(0..2) "ﬁ"(2..5)
    assert_eq!(d.original_span(sp(0, 1)), Some(sp(0, 2)));
    assert_eq!(d.original_span(sp(1, 3)), Some(sp(0, 2)));
    assert_eq!(d.original_span(sp(3, 4)), Some(sp(2, 5)));
    assert_eq!(d.original_span(sp(3, 5)), Some(sp(2, 5)));
    // a span crossing the cluster boundary maps to the union
    assert_eq!(d.original_span(sp(1, 4)), Some(sp(0, 5)));
    assert_eq!(d.original_span(sp(0, 5)), Some(sp(0, 5)));
    assert_eq!(d.original_span(sp(0, 6)), None);
}

#[test]
fn original_span_maps_through_a_decomposition_in_the_middle() {
    // "a" + precomposed é + "b" -> NFD "a" "e" U+0301 "b" (bytes 0..1, 1..2, 2..4, 4..5)
    let n = normalise("a\u{e9}b", NormForm::Nfd);
    assert_eq!(n.text, "ae\u{301}b");
    assert_eq!(n.original_span(sp(0, 1)), Some(sp(0, 1)));
    assert_eq!(n.original_span(sp(1, 2)), Some(sp(1, 3)));
    assert_eq!(n.original_span(sp(2, 4)), Some(sp(1, 3)));
    assert_eq!(n.original_span(sp(4, 5)), Some(sp(3, 4)));
    assert_eq!(n.original_span(sp(0, 5)), Some(sp(0, 4)));
}

#[test]
fn original_span_treats_crlf_as_one_cluster() {
    let n = normalise("\r\n", NormForm::Nfc);
    assert_eq!(n.text, "\r\n");
    assert_eq!(n.original_span(sp(0, 1)), Some(sp(0, 2)));
    assert_eq!(n.original_span(sp(1, 2)), Some(sp(0, 2)));
}

#[test]
fn normalised_is_clone_and_eq_and_distinguishes_forms() {
    let a = normalise("\u{e9}", NormForm::Nfc);
    assert_eq!(a.clone(), a);
    assert_eq!(a.text, "\u{e9}");
    let b = normalise("\u{e9}", NormForm::Nfd);
    assert_ne!(a, b);
    assert_eq!(
        normalise("plain", NormForm::Nfc),
        normalise("plain", NormForm::Nfc)
    );
}

// ---------------------------------------------------------------- tokens

#[test]
fn token_kinds_are_pinned_per_class() {
    let seg = UaxSegmenter::new();
    assert_eq!(
        non_ws(&seg, "\u{e9}t\u{e9}"),
        vec![("\u{e9}t\u{e9}".to_string(), TokenKind::Word)]
    );
    assert_eq!(
        non_ws(&seg, "a1"),
        vec![("a1".to_string(), TokenKind::Word)]
    );
    assert_eq!(
        non_ws(&seg, "3.14"),
        vec![("3.14".to_string(), TokenKind::Number)]
    );
    assert_eq!(
        non_ws(&seg, "\u{bd}"),
        vec![("\u{bd}".to_string(), TokenKind::Number)]
    );
    assert_eq!(non_ws(&seg, "!"), vec![("!".to_string(), TokenKind::Punct)]);
    assert_eq!(non_ws(&seg, ";"), vec![(";".to_string(), TokenKind::Punct)]);
    assert_eq!(non_ws(&seg, "+"), vec![("+".to_string(), TokenKind::Punct)]);
    assert_eq!(
        non_ws(&seg, "\u{2014}"),
        vec![("\u{2014}".to_string(), TokenKind::Punct)]
    );
    assert_eq!(
        non_ws(&seg, "\u{3002}"),
        vec![("\u{3002}".to_string(), TokenKind::Punct)]
    );
    assert_eq!(
        non_ws(&seg, "\u{20ac}"),
        vec![("\u{20ac}".to_string(), TokenKind::Symbol)]
    );
    assert_eq!(
        non_ws(&seg, "\u{a9}"),
        vec![("\u{a9}".to_string(), TokenKind::Symbol)]
    );
    assert_eq!(
        non_ws(&seg, "\u{ff01}"),
        vec![("\u{ff01}".to_string(), TokenKind::Symbol)]
    );
}

#[test]
fn whitespace_tokens_include_tabs_newlines_and_ideographic_space() {
    let seg = UaxSegmenter::new();
    for ws in ["\t", "\n", "\u{3000}"] {
        let toks = seg.tokens(ws, &en());
        assert_eq!(toks.len(), 1, "{ws:?}");
        assert_eq!(toks[0].kind, TokenKind::Whitespace);
        assert_eq!(toks[0].text, ws);
        assert_eq!(toks[0].span, sp(0, ws.len()));
    }
}

#[test]
fn token_spans_are_byte_offsets_into_the_original() {
    let seg = UaxSegmenter::new();
    let text = "\u{e9}! ok";
    let toks = seg.tokens(text, &en());
    let got: Vec<(usize, usize, &str)> = toks
        .iter()
        .map(|t| (t.span.start(), t.span.end(), t.text.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![(0, 2, "\u{e9}"), (2, 3, "!"), (3, 4, " "), (4, 6, "ok")]
    );
}

#[test]
fn token_is_clone_and_eq_and_kind_is_copy() {
    let seg = UaxSegmenter::new();
    let t = seg.tokens("hi", &en()).remove(0);
    assert_eq!(t.clone(), t);
    let k = t.kind;
    let k2 = k; // Copy
    assert_eq!(k, k2);
    assert_eq!(k, TokenKind::Word);
    assert_ne!(TokenKind::Word, TokenKind::Number);
    assert_ne!(TokenKind::Punct, TokenKind::Symbol);
    assert_ne!(TokenKind::Whitespace, TokenKind::Word);
}

#[test]
fn tokens_ignore_the_language_tag() {
    let seg = UaxSegmenter::new();
    let text = "Hello, world 42!";
    assert_eq!(seg.tokens(text, &en()), seg.tokens(text, &de()));
}

// ---------------------------------------------------------------- sentences

#[test]
fn sentence_without_terminal_punctuation_is_one_span_with_uax29_reason() {
    let seg = UaxSegmenter::new();
    let v = seg.sentences("Hello world", &en());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].value, sp(0, 11));
    assert_eq!(v[0].reasons.len(), 1);
    assert_eq!(v[0].reasons[0].rule, "text.sentence.uax29");
    assert_eq!(v[0].reasons[0].span, None);
    assert_eq!(v[0].reasons[0].note, "UAX #29 sentence boundary");
}

#[test]
fn sentence_spans_exclude_surrounding_whitespace() {
    let seg = UaxSegmenter::new();
    let v = seg.sentences("  Hi there.  ", &en());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].value, sp(2, 11));
    assert_eq!(sents(&seg, "  Hi there.  "), vec!["Hi there."]);
}

#[test]
fn sentence_spans_are_byte_offsets_with_multibyte_text() {
    let seg = UaxSegmenter::new();
    let text = "\u{c9}t\u{e9}. \u{c7}a va?";
    let v = seg.sentences(text, &en());
    let spans: Vec<Span> = v.iter().map(|x| x.value).collect();
    assert_eq!(spans, vec![sp(0, 6), sp(7, 14)]);
    assert_eq!(sents(&seg, text), vec!["\u{c9}t\u{e9}.", "\u{c7}a va?"]);
}

#[test]
fn abbreviation_merge_reason_is_exact() {
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["dr"]));
    let v = seg.sentences("Dr. Who is here.", &en());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].value, sp(0, 16));
    assert_eq!(v[0].reasons.len(), 1);
    assert_eq!(v[0].reasons[0].rule, "text.sentence.abbreviation");
    assert_eq!(
        v[0].reasons[0].span,
        Some(semanticant_core::ByteRange::from(sp(0, 2)))
    );
    assert_eq!(
        v[0].reasons[0].note,
        "break after a listed abbreviation removed"
    );
}

#[test]
fn abbreviation_merge_only_affects_the_abbreviation_sentence() {
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["dr"]));
    let text = "Hi. Dr. Who.";
    let v = seg.sentences(text, &en());
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].value, sp(0, 3));
    assert_eq!(v[0].reasons.len(), 1);
    assert_eq!(v[0].reasons[0].rule, "text.sentence.uax29");
    assert_eq!(v[1].value, sp(4, 12));
    assert_eq!(v[1].reasons.len(), 1);
    assert_eq!(v[1].reasons[0].rule, "text.sentence.abbreviation");
    assert_eq!(
        v[1].reasons[0].span,
        Some(semanticant_core::ByteRange::from(sp(4, 6)))
    );
}

#[test]
fn abbreviation_entries_ignore_any_number_of_trailing_dots() {
    let seg = UaxSegmenter::with_abbreviations(AbbreviationSet::from_entries(["Dr.."]));
    assert_eq!(sents(&seg, "Dr. Who is here."), vec!["Dr. Who is here."]);
}

#[test]
fn abbreviation_set_equality_is_case_and_dot_insensitive() {
    assert_eq!(
        AbbreviationSet::from_entries(["Dr."]),
        AbbreviationSet::from_entries(["dr"])
    );
    assert_ne!(
        AbbreviationSet::from_entries(["dr"]),
        AbbreviationSet::from_entries(["mr"])
    );
    assert_ne!(
        AbbreviationSet::from_entries(["dr"]),
        AbbreviationSet::new()
    );
    assert_eq!(AbbreviationSet::new(), AbbreviationSet::default());
    let set = AbbreviationSet::from_entries(["dr"]);
    assert_eq!(set.clone(), set);
}

#[test]
fn abbreviation_set_accepts_owned_strings() {
    let owned = vec![String::from("Dr."), String::from("Mr")];
    assert_eq!(
        AbbreviationSet::from_entries(owned),
        AbbreviationSet::from_entries(["dr", "mr"])
    );
}

#[test]
fn uax_segmenter_default_and_clone_behave_like_new() {
    let text = "One. Two.";
    let a = UaxSegmenter::new();
    let b = UaxSegmenter::default();
    let c = a.clone();
    assert_eq!(a.sentences(text, &en()), b.sentences(text, &en()));
    assert_eq!(a.sentences(text, &en()), c.sentences(text, &en()));
    assert_eq!(sents(&a, text), vec!["One.", "Two."]);
}

#[test]
fn segmenter_trait_is_usable_generically_and_ignores_language() {
    fn count<S: Segmenter>(s: &S, text: &str, lang: &LangTag) -> (usize, usize) {
        (s.tokens(text, lang).len(), s.sentences(text, lang).len())
    }
    let seg = UaxSegmenter::new();
    // "A. B." -> tokens "A" "." " " "B" "." ; two sentences
    assert_eq!(count(&seg, "A. B.", &en()), (5, 2));
    assert_eq!(count(&seg, "A. B.", &de()), (5, 2));
}

#[test]
fn fold_override_text_is_composed_under_strip_marks() {
    let r = FoldRules::new().with_override('x', "e\u{301}");
    assert_eq!(fold("x", &r), "e\u{301}");
    assert_eq!(fold("x", &r.strip_marks(true)), "\u{e9}");
}
