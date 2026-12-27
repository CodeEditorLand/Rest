//! # Fact::Scan::Cache::Store::Path: where one record lives
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Key>) -> PathBuf`: `<Dir>/records/<first two key
//!   chars>/<Key>.json`.
//!
//! ## Limits
//!
//! - The shard is the first two characters of the key; a short key keeps its
//!   whole text as the shard instead of panicking.

/// The record path for `Key` under the cache directory.
pub fn Fn(
	Config:&super::super::Config::Struct,
	Key:&str,
) -> std::path::PathBuf {
	let Shard:&str = &Key[..Key.len().min(2)];

	Config.Dir.join("records").join(Shard).join(format!("{Key}.json"))
}
