//! # Replace::Package::Witness: the witness layout

/// The witness layout: upstream against the current deployment.
pub fn Fn() -> PackageRoot {
	PackageRoot { Original: "vs/../../", Selected: "vs/../" }
}

use super::PackageRoot::PackagePackageRoot as PackageRoot;
