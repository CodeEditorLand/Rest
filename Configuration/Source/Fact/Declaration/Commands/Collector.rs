//! # Fact::Declaration::Commands::Collector: collect command registration calls
//!
//! ## Contract
//!
//! - `Struct`: the full source text, the commands collected so far and the
//!   file-local string constant table.
//!
//! ## Limits
//!
//! - It is private to the `Commands` module tree.

pub mod ImplVisit;

pub mod Is_Alias;

pub mod Is_Register;

pub mod Push_With;

/// Collects `registerCommand('id')` calls (bare or via a registry member).
pub(super) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) Out:Vec<Store::Contract::Command::Type>,

	pub(super) Consts:bbtree::unsync::BBTreeMap<String, String>,
}
