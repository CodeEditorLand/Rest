//! # Replace::Package::PackageRoot: the two package-root layouts

/// The two package-root layouts this product differs between.
///
/// Upstream resolves its package dependencies one directory above the compiled
/// tree (`vs/../../...`); the deployed layout puts them one above the module
/// root (`vs/../...`). The four rules are not four facts - they are one
/// difference between two layouts, applied to four names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagePackageRoot {
	/// The layout the source was written for.
	pub Original: &'static str,

	/// The layout the selected artifact uses.
	pub Selected: &'static str,
}
