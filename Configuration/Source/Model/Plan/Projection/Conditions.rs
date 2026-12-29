//! # Model::Plan::Projection::Conditions: the `Conditions` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Conditions` projection from the store's typed rows in `Knowledge.redb`;
//!   there is no generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Conditions",

	super::super::Read::Conditions::Fn,

	[
		("Kind", "{Kind}"),

		("Expression", "{Expression}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
