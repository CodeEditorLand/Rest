//! # Extension::Builtin::Cache::File_Name: archive name for one pin
//!
//! ## Contract
//!
//! - `Fn(&Pin::BuiltinPin) -> String`: `<name>-<version>.vsix`, for example
//!   `ms-vscode.js-debug-1.151.0.vsix`.
//!
//! ## Limits
//!
//! - Assumes the pin's name and version are already safe single segments;
//!   `Pin::Fn` enforces that before this is called.

/// The archive file name for one pin.
pub fn Fn(Pin: &Pin::BuiltinPin) -> String {
	format!("{}-{}.vsix", Pin.Name, Pin.Version)
}

use super::super::Pin;
