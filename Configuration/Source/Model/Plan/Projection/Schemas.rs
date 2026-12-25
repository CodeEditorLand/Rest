//! # Model::Plan::Projection::Schemas: the `Schemas` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Schemas`
//!   projection from the store's rows (or the generated tree when the store is
//!   absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Schemas",

	super::super::Read::Schemas::Fn,

	[
		("Id", "{Id}"),

		("Kind", "{Kind}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
