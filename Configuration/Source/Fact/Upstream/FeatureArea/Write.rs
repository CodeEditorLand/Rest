//! # Fact::Upstream::FeatureArea::Write: publish the feature area taxonomy rows
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>`: publishes the prepared
//!   `Store::Upstream::FeatureArea` rows inside the active shard transaction
//!   through the family writer; no JSON fact file is written.
//! - `Publish(<Store>, <Root>) -> Result<usize, String>`: derives the rows from
//!   the cited store and upstream owners and publishes them; returns the
//!   derived row count.
//!
//! ## Limits
//!
//! - Publishing only; the derivation stays in `Fn`.

/// Publish the prepared feature area rows.
///
/// # Errors
///
/// Returns a message when a row is invalid, a key repeats or the table cannot
/// be written.
pub(super) fn Fn(
	Store_Path: &Path,

	Rows: &[Store::Upstream::FeatureArea::Type],
) -> Result<usize, String> {
	Store::Upstream::FeatureArea::Write(Store_Path, Rows)
}

/// Derive the feature area taxonomy and publish it into the store.
///
/// # Errors
///
/// Returns a message when an input owner row is absent, a row id repeats, the
/// built-in extension count disagrees with the scanned metadata or the store
/// cannot be written.
pub fn Publish(Store_Path: &Path, Root: &Path) -> Result<usize, String> {
	let Rows = super::Fn::Fn(Store_Path, Root)?;

	Fn(Store_Path, &Rows)?;

	Ok(Rows.len())
}

use std::path::Path;
