//! # Bundle::Workbench::Entries::Sessions: the Sessions boot entry
//!
//! ## Contract
//!
//! - `Const`: the working boot entry for the Sessions variant.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The working boot entry for the Sessions variant.
pub(in crate::Bundle::Workbench) const Const:&str =
	"vs/sessions/electron-browser/sessions.js";
