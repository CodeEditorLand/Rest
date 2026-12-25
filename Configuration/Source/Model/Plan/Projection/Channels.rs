//! # Model::Plan::Projection::Channels: the `Channels` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Channels`
//!   projection from the store's rows (or the generated tree when the store is
//!   absent).
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing tree reads as an empty row
//!   set.

Store::Projection! {
	Fn,

	"Channels",

	super::super::Read::Channels::Fn,

	[
		("Id", "{Id}"),

		("Service", "{Service}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
