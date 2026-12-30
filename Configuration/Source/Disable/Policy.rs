//! # Disable::Policy: the authored disable selections and retained suffixes
//!
//! ## Contract
//!
//! - `Schema`: policy schema tag `Land.Rest.DisablePolicy/1`.
//! - `Witness`: the authored witness selections, each naming one
//!   capability/contribution subject and the module that implements it.
//! - `Retained`: module suffixes withheld from blanking because their services
//!   still have consumers outside the disabled set.
//! - `Witness` and `Retained` are the one authored policy owner;
//!   `Disable::Witness::Fn` and `Disable::Retained::Fn` read these tables
//!   directly.
//!
//! ## Limits
//!
//! - Authored Rust table only; no JSON policy file is read or parsed.

/// Policy schema tag.
pub const Schema:&str = "Land.Rest.DisablePolicy/1";

/// What one witness selection is about.
#[derive(Clone, Copy)]
pub enum WitnessSubject {
	/// A product capability the product does not provide.
	Capability(&'static str),

	/// A contribution identity the product does not provide.
	Contribution(&'static str),
}

/// One authored disable witness selection.
pub struct WitnessRow {
	/// The capability or contribution the product does not provide.
	pub Subject:WitnessSubject,

	/// The workbench module that implements it.
	pub Module:&'static str,
}

/// Authored disable witness selections.
pub const Witness:&[WitnessRow] = &[
	WitnessRow {
		Subject:WitnessSubject::Capability("IssueReporter"),

		Module:"workbench/contrib/issue/browser/issue.contribution.js",
	},
	WitnessRow {
		Subject:WitnessSubject::Capability("IssueReporter"),

		Module:"workbench/contrib/issue/electron-browser/issue.contribution.js",
	},
	WitnessRow {
		Subject:WitnessSubject::Capability("ProcessExplorer"),

		Module:"workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.js",
	},
];

/// Authored retained module suffixes (leading slash; compared on the
/// normalised suffix with a segment boundary).
pub const Retained:&[&str] = &[
	"/workbench/contrib/issue/browser/issue.contribution.js",
	"/workbench/contrib/issue/electron-browser/issue.contribution.js",
];
