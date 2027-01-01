//! # Bundle::Workbench::Entry::Kind_Of: the manifest kind of one file
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> &'static str`: the manifest kind of one bundle-relative
//!   file (`entry`, `sourcemap`, `css`, `wasm`, `worker`, `nls`, `chunk`,
//!   `product` or `asset`).
//!
//! ## Limits
//!
//! - It classifies by suffix only.

/// The manifest kind of one bundle-relative file.
pub(in crate::Bundle::Workbench) fn Fn(
	Relative:&str,

	Entry:&str,
) -> &'static str {

	if Relative == Entry {
		return "entry";
	}

	let Lower = Relative.to_ascii_lowercase();

	if Lower.ends_with(".map") {
		"sourcemap"
	} else if let Some(Kind) = super::super::Assets::Kind::Fn(Relative) {
		Kind
	} else if Lower.ends_with(".js")

		|| Lower.ends_with(".mjs")

		|| Lower.ends_with(".cjs")

	{
		"chunk"
	} else if Lower.ends_with("product.json") {
		"product"
	} else {
		"asset"
	}
}
