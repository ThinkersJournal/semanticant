//! Host crate for the repository's runnable examples; it has no API.
//!
//! It also compiles and runs the README's code block as a doctest, so the README cannot drift from the API.
#![doc = include_str!("../../../README.md")]
