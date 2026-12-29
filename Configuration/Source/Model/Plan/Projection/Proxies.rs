//! # Model::Plan::Projection::Proxies: the `Proxies` projection declaration and render
//!
//! ## Contract
//!
//! - Fn(<Store>, <Revision>) -> Result<String, String>: renders the `Proxies`
//!   projection from the store's typed rows in `Knowledge.redb`; there is no
//!   generated JSON table fallback.
//!
//! ## Limits
//!
//! - A missing or null field renders as -; a missing store is an error from the
//!   reader.

Store::Projection! {
	Fn,

	"Proxies",

	super::super::Read::Proxies::Fn,

	[
		("ID", "{ID}"),

		("Interface", "{Interface}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	],
}
