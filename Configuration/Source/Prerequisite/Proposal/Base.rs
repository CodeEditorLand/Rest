//! # Prerequisite::Proposal::Base: the proposal address base
//!
//! ## Contract
//!
//! - `Const`: the base the proposal addresses are built from.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The base the proposal addresses are built from.
pub(super) const Const: &str =
	"https://raw.githubusercontent.com/microsoft/vscode/main/src/vscode-dts";
