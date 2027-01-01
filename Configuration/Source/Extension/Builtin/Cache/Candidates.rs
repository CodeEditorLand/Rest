//! # Extension::Builtin::Cache::Candidates: archive paths in lookup order
//!
//! ## Contract
//!
//! - `Fn(&[PathBuf], &Pin::BuiltinPin) -> Vec<PathBuf>`: joins each directory
//!   with `Cache::File_Name::Fn(Pin)` in the order given.
//!
//! ## Limits
//!
//! - Does not check whether any candidate exists or verifies its bytes.

/// Every candidate archive path in lookup order.
pub fn Fn(Directories: &[PathBuf], Pin: &Pin::BuiltinPin) -> Vec<PathBuf> {
	let FileName = super::File_Name::Fn(Pin);

	Directories.iter().map(|Each| Each.join(&FileName)).collect()
}

use std::path::PathBuf;

use super::super::Pin;
