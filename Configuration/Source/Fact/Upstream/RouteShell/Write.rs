//! # Fact::Upstream::RouteShell::Write: publish the reflected rows into the store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the typed
//!   `Upstream::RouteShell` table in `Target/Knowledge.redb` with `<Rows>` and
//!   returns the row count. No JSON fact file is written.
//! - Refuses a store that cannot be written as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Does not sort the rows; `Read` returns them in key (variant) order.
//! - Sky's `ShellTable.ts` remains the upstream input.

/// Publish the reflected rows into the store's `RouteShell` family.
///
/// # Errors
///
/// Returns a message when the typed rows cannot be written to the store.
pub fn Fn(
	Store_Path: &Path,

	Rows: &[Common::RouteShell::Row::Row],
) -> Result<usize, String> {
	let Typed: Vec<Store::Upstream::RouteShell::Type> = Rows
		.iter()
		.map(|Each| {
			Store::Upstream::RouteShell::Type {
				Variant: Each.Variant.clone(),

				Page: Each.Page.clone(),

				RouteID: Each.RouteID.clone(),

				Routes: Each.Routes.clone(),

				Boot: Each.Boot,

				PackName: Each.PackName.clone(),

				Desktop: Each.Desktop.clone(),

				Origin: Each.Origin.clone(),
			}
		})
		.collect();

	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| Store::Upstream::RouteShell::Write(Store_Path, &Typed),
	)?;

	Ok(Typed.len())
}

use std::path::Path;
