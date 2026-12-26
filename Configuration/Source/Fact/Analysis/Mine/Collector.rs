//! # Fact::Analysis::Mine::Collector: collect call motifs from one program
//!
//! ## Contract
//!
//! - `Struct`: the full source text, its line index and the motifs collected so
//!   far.
//!
//! ## Limits
//!
//! - It is private to the `Mine` module tree.

pub mod ImplVisit;

/// Collects call motifs from one program.
pub(super) struct Struct<'a> {

	pub(super) Text:&'a str,

	pub(super) Lines:crate::Fact::Analysis::Match::Extract::Index::Struct,

	pub(super) Out:Vec<super::Hit::Struct>,
}
