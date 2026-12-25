//! # Model::Plan::Projection::Extensions: the `Extensions` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Extensions` projection from the store's rows (or the generated tree when
//!   the store is absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Extensions",

	super::super::Read::Extensions::Fn,

	[
		("Id", "{Id}"),

		("Directory", "{Directory}"),

		("Version", "{Version}"),

		("Main", "{Main}"),

		("Browser", "{Browser}"),

		("Dependencies", "{Dependencies}"),
	],
}
