//! # Server::Product::Fn

/// Resolve the policy for `Out` under the caller's gates.
pub fn Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct {

	let Variant = crate::Define::Variant::Fn();

	let Store = crate::CLI::Run::Service::Store::Path();

	let Store = Path::new(&Store);

	let Resolved = Resolve(Store, Variant.as_deref());

	// The build driver supplies `LandBundleMode` (`bundled` or `modules`).
	// Bundled products must keep their static imports for Rolldown; applying
	// the modules-mode sequential loader would leave runtime dynamic imports
	// pointing at modules that are not in the bundle.
	let Bundled = matches!(
		std::env::var("LandBundleMode").ok().as_deref().map(str::trim),

		Some(Value) if Value.eq_ignore_ascii_case("bundled")
	);

	Struct {
		Bundled,

		Defines:match crate::Define::Rules::Fn(Store, Variant.as_deref()) {
			Ok(Each) => Each,

			Err(Cause) => {
				println!("refused\tfreeze rules: {Cause}");

				Vec::new()
			},
		},

		Drag:crate::Rewrite::Shapes::Drag::Extract::Fn(Out),

		Disable,

		DisableUIFixes,

		Contracts:Resolved.Contracts,

		Disabled:Resolved.Disabled,

		Configure_Selections:Resolved.Configure,

		Sequential_Selections:Resolved.Sequential,
	}
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Server::Product::{
		Resolve::Fn as Resolve,
		Resolved::Struct as Resolved,
		Struct,
	},
	Substitute,
};
