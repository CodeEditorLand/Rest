//! # Fact::Declaration::Schemas::Collector: collect top-level declarations and members
//!
//! ## Contract
//!
//! - `Struct`: the full source text, its line index and the declarations
//!   collected so far.
//!
//! ## Limits
//!
//! - It is private to the `Schemas` module tree.

pub mod Shape;

pub mod Text;

pub mod Walk;

/// Collects top-level declarations and their members.
pub(super) struct Struct<'a> {

	pub(super) Text:&'a str,

	pub(super) Lines:crate::Fact::Analysis::Match::Extract::Index::Struct,

	pub(super) Out:Vec<Store::Contract::Schema::Type>,
}
