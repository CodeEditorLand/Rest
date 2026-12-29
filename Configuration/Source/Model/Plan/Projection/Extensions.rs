//! # Model::Plan::Projection::Extensions: the `Extensions` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Extensions` projection from the store's typed rows in `Knowledge.redb`;
//!   there is no generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Extensions",

	super::super::Read::Extensions::Fn,

	[
		("ID", "{ID}"),

		("Directory", "{Directory}"),

		("Version", "{Version}"),

		("Main", "{Main}"),

		("Browser", "{Browser}"),

		("Dependencies", "{Dependencies}"),
	],
}
