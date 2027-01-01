//! # Fact::Upstream::EffectClaims::Write: publish the reflected rows into the store
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: replaces the typed
//!   `Upstream::EffectClaim` table in `Target/Knowledge.redb` with `<Rows>` and
//!   returns the row count. No JSON fact file is written.
//! - Refuses a store that cannot be written as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Does not sort the rows; `Read` returns them in key order.
//! - Mountain's `Track/Effect` modules remain the upstream input.

/// Publish the reflected rows into the store's `EffectClaim` family.
///
/// # Errors
///
/// Returns a message when the typed rows cannot be written to the store.
pub fn Fn(
	Store_Path: &Path,

	Rows: &[super::Row::ContractRowRow],
) -> Result<usize, String> {
	let Typed: Vec<Store::Upstream::EffectClaim::Type> = Rows
		.iter()
		.map(|Each| {
			Store::Upstream::EffectClaim::Type {
				Domain: Each.Domain.clone(),

				Method: Each.Method.clone(),

				Kind: Each.Kind.clone(),

				Known: Each.Known,
			}
		})
		.collect();

	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| Store::Upstream::EffectClaim::Write(Store_Path, &Typed),
	)?;

	Ok(Typed.len())
}

use std::path::Path;
