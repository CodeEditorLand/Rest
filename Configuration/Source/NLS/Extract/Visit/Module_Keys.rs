//! # NLS::Extract::Visit::Module_Keys: collect keys and messages in order
//!
//! ## Contract
//!
//! - `VisitModule_Keys`: the keys and default messages collected so far, in
//!   source order, keeping repeated keys.
//!
//! ## Limits
//!
//! - It is private to the `Extract` module tree.

pub mod ImplVisit;

/// Collects every key and default message of one module in source order,
/// keeping repeated keys.
pub(crate) struct VisitModule_Keys {
	pub(crate) Keys: Vec<super::super::Contract::Key::ContractKeyEnum>,

	pub(crate) Messages: Vec<String>,
}
