//! Tiny shared types for SemanticAnt. No model, no language hard-coded; the only dependency is `ant-trace`.
//!
//! * [`Span`]: a byte range into the original text.
//! * [`LangTag`]: a syntactically validated BCP 47 tag; never defaulted.
//! * [`Reason`] and [`Verdict`]: every result carries the reasons for it (re-exported from `ant-trace`;
//!   a reason's span is a [`ByteRange`], and a [`Span`] converts into one).
//! * [`Provenance`]: where data came from, under what licence, with credit.
//! * [`pack`]: the data-pack manifest types and their validation (parsing and
//!   checksumming live in a later crate, so this one stays dependency-free).
//!
//! Stable identifiers are deliberately absent: global identity belongs to OntologicAnt.
#![forbid(unsafe_code)]

mod error;
mod lang;
pub mod pack;
mod provenance;
mod span;

pub use ant_trace::{ByteRange, Reason, Verdict};
pub use error::CoreError;
pub use lang::LangTag;
pub use provenance::Provenance;
pub use span::Span;
