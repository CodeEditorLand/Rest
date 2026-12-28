//! # Extension::Builtin::Cache::Write: atomically store a verified archive
//!
//! ## Contract
//!
//! - `Fn(&Path, &Pin::Struct, &[u8]) -> Result<(), String>`: creates the cache
//!   directory, writes the bytes to a unique hidden temporary sibling, then
//!   renames it to `<name>-<version>.vsix`, replacing an existing archive of
//!   the same name.
//! - `MUST` remove the temporary file on every failure path and leave any
//!   previous archive untouched until the rename (mechanism: explicit
//!   `remove_file` on error and same-directory rename).
//!
//! ## Limits
//!
//! - Assumes the bytes were already verified against the pin; it does not
//!   hash them again.
//! - Two concurrent writers may race on the final rename; losing the race to
//!   an already-present file is treated as success.

/// Store verified archive bytes in `Directory` without leaving a partial file.
pub fn Fn(
	Directory:&Path,

	Pin:&Pin::Struct,

	Bytes:&[u8],
) -> Result<(), String> {
	static NEXT:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	std::fs::create_dir_all(Directory).map_err(|Cause| {
		format!("create {}: {Cause}", Directory.display())
	})?;

	let FileName = super::File_Name::Fn(Pin);

	let Target = Directory.join(&FileName);

	let Temp = Directory.join(format!(
		".{FileName}.{}.{}.tmp",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	std::fs::write(&Temp, Bytes).map_err(|Cause| {
		let _ = std::fs::remove_file(&Temp);

		format!("write {}: {Cause}", Temp.display())
	})?;

	if Target.exists() {
		if let Err(Cause) = std::fs::remove_file(&Target) {
			let _ = std::fs::remove_file(&Temp);

			return Err(format!("replace {}: {Cause}", Target.display()));
		}
	}

	if let Err(Cause) = std::fs::rename(&Temp, &Target) {
		let _ = std::fs::remove_file(&Temp);

		if Target.is_file() {
			return Ok(());
		}

		return Err(format!("publish {}: {Cause}", Target.display()));
	}

	Ok(())
}

use std::path::Path;

use super::super::Pin;
