//! Host crate for the repository's runnable examples; it has no API.
//!
//! It also compiles and runs the README's code block as a doctest, so the README cannot drift from the API.
#![doc = include_str!("../../../README.md")]

/// The `semanticant-core` README, run as a doctest.
#[doc = include_str!("../../semanticant-core/README.md")]
pub mod core_readme {}

/// The `semanticant-lexicon` README, run as a doctest.
#[doc = include_str!("../../semanticant-lexicon/README.md")]
pub mod lexicon_readme {}
