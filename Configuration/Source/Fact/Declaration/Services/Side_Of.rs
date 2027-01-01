//! # Fact::Declaration::Services::Side_Of: which side a module belongs to
//!
//! ## Contract
//!
//! - `Fn(<Module>) -> String`: `browser` for `/browser/`, `node` for `/node/`,
//!   `both` for `/common/`, else `unknown`.
//!
//! ## Limits
//!
//! - It is a directory convention, not a proof of runtime side.

/// Which side a module belongs to, by VSCode's own directory convention.
///
/// A convention, not a proof: a module under `/browser/` is browser-side, one
/// under `/node/` is node-side, one under `/common/` runs on both; anything
/// else is `unknown` and is reported as such rather than defaulted.
pub(crate) fn Fn(Module:&str) -> String {

	if Module.contains("/browser/") {
		String::from("browser")
	} else if Module.contains("/node/") {
		String::from("node")
	} else if Module.contains("/common/") {
		String::from("both")
	} else {
		String::from("unknown")
	}
}
