//! # Configuration::Request::Compiler::JSX: whether JSX is enabled
//!
//! ## Contract
//!
//! - `JSX(&self) -> bool`: always `false`.
//!
//! ## Limits
//!
//! - JSX detection is not implemented here.

impl Struct {

	/// Whether JSX is enabled. Always `false`: these options never enable JSX.
	pub fn JSX(&self) -> bool { false }
}

use super::Struct;
