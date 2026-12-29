//! # Model::Plan::Projection::Services: the `Services` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Services`
//!   projection from the store's typed rows in `Knowledge.redb`; there is no
//!   generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Services",

	super::super::Read::Services::Fn,

	[
		("ID", "{ID}"),

		("Symbol", "{Symbol}"),

		("Side", "{Side}"),

		("Dependents", "{Dependents}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
