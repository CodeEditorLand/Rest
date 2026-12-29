//! # Model::Plan::Projection::Commands: the `Commands` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Commands`
//!   projection from the store's typed rows in `Knowledge.redb`; there is no
//!   generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Commands",

	super::super::Read::Commands::Fn,

	[
		("ID", "{ID}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
