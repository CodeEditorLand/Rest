//! # Model::Plan::Projection::Commands: the `Commands` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Commands`
//!   projection from the store's rows (or the generated tree when the store is
//!   absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Commands",

	super::super::Read::Commands::Fn,

	[
		("Id", "{Id}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
