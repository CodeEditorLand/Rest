//! # Bundle::Workbench::Entries::Electron: the Electron boot entry
//!
//! ## Contract
//!
//! - `Const`: the working boot entry for the Electron variant.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The working boot entry for the Electron variant.
pub(in crate::Bundle::Workbench) const Const:&str =
	"vs/code/electron-browser/workbench/workbench.js";
