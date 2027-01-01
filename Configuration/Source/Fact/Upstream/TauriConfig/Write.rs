//! # Fact::Upstream::TauriConfig::Write: publish the reflected rows into the store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the typed
//!   `Upstream::TauriConfig` table in `Target/Knowledge.redb` with `<Rows>` and
//!   returns the row count. No JSON fact file is written.
//! - Refuses a store that cannot be written as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Does not sort the rows; `Read` returns them in key order.
//! - The raw `Element/Mountain/tauri.conf.json` remains the upstream input.

/// Publish the reflected rows into the store's `TauriConfig` family.
///
/// # Errors
///
/// Returns a message when the typed rows cannot be written to the store.
pub fn Fn(
	Store_Path: &Path,

	Rows: &[Common::TauriConfig::Row::Row],
) -> Result<usize, String> {
	let Typed: Vec<Store::Upstream::TauriConfig::Type> = Rows
		.iter()
		.map(|Each| {
			Store::Upstream::TauriConfig::Type {
				Key: Each.Key.clone(),

				Value: Each.Value.clone(),

				Kind: Each.Kind.clone(),

				Origin: Each.Origin.clone(),
			}
		})
		.collect();

	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| Store::Upstream::TauriConfig::Write(Store_Path, &Typed),
	)?;

	Ok(Typed.len())
}

use std::path::Path;
