//! # Model::Plan::Projection::Workarounds: the `Workarounds` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the
//!   `Workarounds` projection from the store's rows (or the generated tree when
//!   the store is absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Workarounds",

	super::super::Read::Workarounds::Fn,

	[
		("Id", "{Id}"),

		("Kind", "{Kind}"),

		("Cause", "{Cause}"),

		("Retire", "{Retire}"),

		("Target", "{Target}"),

		("Mechanism", "{Mechanism}"),

		("Status", "{Status}"),
	],

	Selection: |One: &serde_json::Value| One["Element"] == "Rest",
}
