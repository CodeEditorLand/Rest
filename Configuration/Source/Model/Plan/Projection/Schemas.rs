//! # Model::Plan::Projection::Schemas: the `Schemas` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Schemas`
//!   projection from the store's typed rows in `Knowledge.redb`; there is no
//!   generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Schemas",

	super::super::Read::Schemas::Fn,

	[
		("ID", "{ID}"),

		("Kind", "{Kind}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
