//! # Fact::Declaration::Commands::Collector: collect command registrations
//!
//! ## Contract
//!
//! - `CommandsCollectorRow`: the full source text, the commands collected so
//!   far, the file-local string constant table, the cross-file constant/enum
//!   table and the action-class nesting depth.
//!
//! ## Limits
//!
//! - It is private to the `Commands` module tree.

pub mod Callee_Name;

pub mod ImplVisit;

pub mod Is_Action_Class;

pub mod Is_Alias;

pub mod Is_Register;

pub mod Object_ID;

pub mod Push_With;

pub mod Resolve_ID;

/// Collects command registrations from the registration and action shapes.
pub(super) struct CommandsCollectorRow<'a, 'e> {
	pub(super) Text: &'a str,

	pub(super) Out: Vec<Store::Contract::Command::Type>,

	pub(super) Consts: bbtree::unsync::BBTreeMap<String, String>,

	pub(super) Enums: &'e bbtree::unsync::BBTreeMap<String, String>,

	pub(super) Action_Depth: usize,
}
