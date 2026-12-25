//! # Model::Plan::Projection::Conditions: the `Conditions` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Conditions` projection from the store's rows (or the generated tree when
//!   the store is absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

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
