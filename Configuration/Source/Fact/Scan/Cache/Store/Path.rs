//! # Fact::Scan::Cache::Store::Path: where one record lives
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Key>) -> PathBuf`: delegates to
//!   `Hosted::FactScan::Store::Path::Fn`, producing `<Directory>/records/<first
//!   two key chars>/<Key>.json`.
//!
//! ## Limits
//!
//! - The shard is the first two characters of the key; a short key keeps its
//!   whole text as the shard instead of panicking.

/// The record path for `Key` under the cache directory.
pub fn Fn(
	Config:&Hosted::FactScan::Configuration::Struct,

	Key:&str,
) -> std::path::PathBuf {

	Hosted::FactScan::Store::Path::Fn(Config, Key)
}
