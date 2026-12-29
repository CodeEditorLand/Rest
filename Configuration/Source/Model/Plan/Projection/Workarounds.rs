//! # Model::Plan::Projection::Workarounds: the `Workarounds` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Workarounds` projection from the store's typed rows in `Knowledge.redb`;
//!   there is no generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Workarounds",

	super::super::Read::Workarounds::Fn,

	[
		("ID", "{ID}"),

		("Kind", "{Kind}"),

		("Cause", "{Cause}"),

		("Retire", "{Retire}"),

		("Target", "{Target}"),

		("Mechanism", "{Mechanism}"),

		("Status", "{Status}"),
	],

	Selection: |One: &serde_json::Value| One["Element"] == "Rest",
}
