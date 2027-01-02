//! # Modules::Semver: compare a package version against a range
//!
//! ## Contract
//!
//! - `Satisfies(<Range>, <Version>) -> Option<bool>`: whether `<Version>`
//!   satisfies the npm-style `<Range>`, or `None` when either the version or
//!   the range cannot be interpreted.
//! - `MUST` support the range forms package manifests use for `engines` and
//!   `peerDependencies`: `*`/`x`, exact and partial versions, `=`, `>`, `>=`,
//!   `<`, `<=`, `^`, `~`, hyphen ranges (`a - b`), whitespace-separated
//!   intersections and `||` alternatives.
//! - `MUST` be conservative: an unparseable range or version answers `None`,
//!   never a false mismatch.
//! - `Normalize_Range(<range>) -> String`: trim a range and read an empty one
//!   as unconstrained (`*`).
//! - `Accepts(<range>, <version>) -> bool`: whether a version satisfies a
//!   range, accepting conservatively when the range or version cannot be
//!   interpreted (mechanism: `Satisfies`).
//! - `Exact_Pin(<range>, <version>) -> bool`: whether the range is the exact
//!   installed version, so a prerelease pin such as `0.0.2-205` prefers that
//!   suffix over another with the same numeric core.
//! - `Version_Order(<a>, <b>) -> Ordering`: candidate ordering for placement:
//!   numeric components first, then the prerelease suffix (a release ranks
//!   above the same core with a suffix, numeric identifiers compared
//!   numerically).
//!
//! ## Limits
//!
//! - The range grammar and ordering live in `Hosted::ExtensionCompatibility`;
//!   this module is the Rest placement facade over that one owner.
//! - A prerelease/build suffix on the version is ignored for ordering, and
//!   npm's prerelease opt-in rules are not modelled.
//! - `!=`, `npm:` aliases, tags and workspace/file specs are not ranges and
//!   answer `None`.

/// Whether `Version_Text` satisfies `Range`, or `None` when either cannot be
/// interpreted.
pub(in crate::Modules) fn Satisfies(
	Range: &str,

	Version_Text: &str,
) -> Option<bool> {
	Hosted::ExtensionCompatibility::Range::Satisfies::Fn(Range, Version_Text)
}

/// A trimmed range; an empty range is unconstrained.
pub(crate) fn Normalize_Range(Range: &str) -> String {
	Hosted::ExtensionCompatibility::Range::Normalize_Range::Fn(Range)
}

/// Whether `Range` accepts the installed `Version`; an unparseable range or
/// an unversioned package is accepted conservatively.
pub(crate) fn Accepts(Range: &str, Version: Option<&str>) -> bool {
	Hosted::ExtensionCompatibility::Range::Accepts::Fn(Range, Version)
}

/// Whether `Range` is the exact installed version `Version` (after trimming
/// a leading `=` or `v`), so a prerelease pin such as `0.0.2-205` prefers
/// `0.0.2-205` over another suffix with the same numeric core.
pub(crate) fn Exact_Pin(Range: &str, Version: &str) -> bool {
	Hosted::ExtensionCompatibility::Range::Exact_Pin::Fn(Range, Version)
}

/// Order two installed version strings for candidate selection.
pub(crate) fn Version_Order(A: &str, B: &str) -> std::cmp::Ordering {
	Hosted::ExtensionCompatibility::Range::Version_Order::Fn(A, B)
}

#[cfg(test)]
mod Tests;
