//! # Fact::Scan::Cache::Key::Enums: digest of the cross-file enum/const table
//!
//! ## Contract
//!
//! - `Fn(<Table>) -> String`: delegates to
//!   `Hosted::FactScan::Digest::Pairs::Fn` - SHA-256 of every `(key, value)`
//!   pair in the map's key order, each written as `<key length>:<key><value
//!   length>:<value>`.
//!
//! ## Limits
//!
//! - The table is already key-sorted by its map type; the length prefixes make
//!   the material unambiguous without escaping.

/// The digest of the merged cross-file enum/const table.
pub fn Fn(Table: &bbtree::unsync::BBTreeMap<String, String>) -> String {
	Hosted::FactScan::Digest::Pairs::Fn(Table)
}
