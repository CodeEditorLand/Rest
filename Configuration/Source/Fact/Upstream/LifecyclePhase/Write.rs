//! # Fact::Upstream::LifecyclePhase::Write: publish the reflected rows into the store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the typed
//!   `Upstream::LifecyclePhase` table in `Target/Knowledge.redb` with `<Rows>`
//!   and returns the row count. No JSON fact file is written.
//! - Refuses a store that cannot be written as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Does not sort the rows; the family key keeps declaration order.
//! - The pinned VS Code `lifecycle.ts` remains the upstream input.

/// Publish the reflected rows into the store's `LifecyclePhase` family.
///
/// # Errors
///
/// Returns a message when the typed rows cannot be written to the store.
pub fn Fn(
	Store_Path: &Path,

	Rows: &[Common::LifecyclePhase::Row::Row],
) -> Result<usize, String> {
	let Typed: Vec<Store::Upstream::LifecyclePhase::Type> = Rows
		.iter()
		.map(|Each| {
			Store::Upstream::LifecyclePhase::Type {
				Name: Each.Name.clone(),

				Value: Each.Value,

				Origin: Each.Origin.clone(),
			}
		})
		.collect();

	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| Store::Upstream::LifecyclePhase::Write(Store_Path, &Typed),
	)?;

	Ok(Typed.len())
}

use std::path::Path;
