//! # Extension::Builtin::Cache::Write: atomically store a verified archive
//!
//! ## Contract
//!
//! - `Fn(&Path, &Pin::BuiltinPin, &[u8]) -> Result<(), String>`: creates the
//!   cache directory and replaces `<name>-<version>.vsix` through the shared
//!   `Hosted::File::Port::Local::Atomic_Replace` operation, which uses
//!   `Hosted::File::Writes::WriteAtomicBytes` (unique hidden temporary sibling +
//!   rename).
//! - `MUST` leave any previous archive untouched until the rename and remove
//!   the temporary on every failure path (mechanism: shared atomic writer).
//!
//! ## Limits
//!
//! - Assumes the bytes were already verified against the pin; it does not hash
//!   them again.
//! - Two concurrent writers may race on the final rename; losing the race to an
//!   already-present file is treated as success.

/// Store verified archive bytes in `Directory` without leaving a partial file.
pub fn Fn(
	Directory: &Path,

	Pin: &Pin::BuiltinPin,

	Bytes: &[u8],
) -> Result<(), String> {
	let FileName = super::File_Name::Fn(Pin);

	let Target = Directory.join(&FileName);

	Hosted::File::Port::Local::PortLocal::New()
		.Atomic_Replace(&Target, Bytes)
		.map_err(|Cause| Cause.to_string())?;

	Ok(())
}

use std::path::Path;

use Hosted::File::Port::{Local, Provider, Provider::PortProvider as _};

use super::super::Pin;
