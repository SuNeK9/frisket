//! Deterministic LL(2) Frisket Mark parser, static semantics checker, and canonical formatter.

#![forbid(unsafe_code)]

mod attrs;
mod blocks;
pub mod fmt;
mod inline;
pub mod parse;
pub mod sema;

pub use fmt::fmt_document;
pub use parse::parse_document;
pub use sema::check_semantics;
