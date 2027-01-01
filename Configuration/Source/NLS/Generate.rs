//! # NLS::Generate: one language's bundle from a key map
//!
//! ## Contract
//!
//! - `Fn(Entries: &BBTreeMap<String, String>, Language: &str) ->
//!   Bundle::NLSBundleRow`: creates a bundle for `<Language>`, adds every
//!   entry, and seals its digest with `Bundle::NLSBundleRow::Compute`.
//! - `MUST` carry every entry of `<Entries>` into the bundle (mechanism: loop
//!   over the map).
//! - `MUST` seal the digest once, here (mechanism: one `Compute` call).
//!
//! ## Limits
//!
//! - Adds entries with no comment (`Bundle::NLSBundleRow::Add` sets `Comment:
//!   None`).
//! - Does not infer `<Language>`; the caller must supply it.
//! - Entry and digest order follow the map's iteration order.
//!
//! Because: the digest is sealed in exactly one place.

/// Build and seal one language's bundle.
pub fn Fn(
	Entries: &BBTreeMap<String, String>,

	Language: &str,
) -> Bundle::NLSBundleRow {
	let mut Result = Bundle::NLSBundleRow::Fn(Language);

	for (Key, Value) in Entries {
		Result.Add(Key, Value);
	}

	Result.Compute();

	Result
}

use bbtree::unsync::BBTreeMap;

use crate::NLS::Bundle;
