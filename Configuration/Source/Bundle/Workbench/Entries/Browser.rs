//! # Bundle::Workbench::Entries::Browser: the browser boot entry
//!
//! ## Contract
//!
//! - `Const`: the working boot entry for the browser and base workbench
//!   variants.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The working boot entry for the browser and base workbench variants.
pub(in crate::Bundle::Workbench) const Const:&str =
	"vs/code/browser/workbench/workbench.js";
