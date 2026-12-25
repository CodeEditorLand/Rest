//! # Model::Plan::Projection::Services: the `Services` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Services`
//!   projection from the store's rows (or the generated tree when the store is
//!   absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Services",

	super::super::Read::Services::Fn,

	[
		("Id", "{Id}"),

		("Symbol", "{Symbol}"),

		("Side", "{Side}"),

		("Dependents", "{Dependents}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
