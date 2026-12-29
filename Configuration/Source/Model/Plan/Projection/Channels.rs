//! # Model::Plan::Projection::Channels: the `Channels` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Channels`
//!   projection from the store's typed rows in `Knowledge.redb`; there is no
//!   generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Channels",

	super::super::Read::Channels::Fn,

	[
		("ID", "{ID}"),

		("Service", "{Service}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
