#![allow(missing_docs)]
//! README sentence added after reader trial round 9 (docs/FRESH-EYES-ROUND-9.md).
use semanticant_core::Span;

#[test]
fn two_empty_spans_never_overlap_even_when_equal() {
    let e = Span::new(2, 2).unwrap();
    assert!(!e.overlaps(&e));
    assert!(!Span::new(0, 0).unwrap().overlaps(&Span::new(0, 5).unwrap()));
    assert!(!Span::new(5, 5).unwrap().overlaps(&Span::new(0, 5).unwrap()));
    // inside another span, strictly, it does
    assert!(Span::new(2, 2).unwrap().overlaps(&Span::new(0, 5).unwrap()));
}
