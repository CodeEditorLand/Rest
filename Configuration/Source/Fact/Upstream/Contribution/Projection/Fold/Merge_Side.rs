//! # Fact::Upstream::Contribution::Projection::Fold::Merge_Side: merge two runtime side facts
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> String`: merges two side facts into one runtime side:
//!   `both`, else the known side, else `unknown`, else empty.
//!
//! ## Limits
//!
//! - Only `browser`, `node` and `both` are known; any other non-empty value
//!   counts as `unknown`.

/// Merges two side facts into one runtime side: `both` when a common row or
/// both a browser and a node row exists, else the known side, else `unknown`.
pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Left: &str,
	Right: &str,
) -> String {
	let mut Browser = false;

	let mut Node = false;

	let mut Both = false;

	let mut Unknown = false;

	for Side in [Left, Right] {
		match Side {
			"browser" => Browser = true,

			"node" => Node = true,

			"both" => Both = true,

			"" => {},

			_ => Unknown = true,
		}
	}

	if Both || (Browser && Node) {
		String::from("both")
	} else if Browser {
		String::from("browser")
	} else if Node {
		String::from("node")
	} else if Unknown {
		String::from("unknown")
	} else {
		String::new()
	}
}
