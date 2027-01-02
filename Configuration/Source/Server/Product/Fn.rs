//! # Server::Product::Fn: resolve the policy for `Out` under the caller's gates

/// Resolve the policy for `Out` under the caller's gates.
pub fn Fn(Out: &Path, Disable: bool, DisableUIFixes: bool) -> ServerProduct {
	let Variant = crate::Define::Variant::Fn();

	let Store = crate::CLI::Run::Service::Store::Path();

	let Store = Path::new(&Store);

	let mut Resolved = Resolve(Store, Variant.as_deref());

	// Opt-in contribution-liveness DCE (`LAND_CONTRIBUTION_DCE`): the derived
	// table is only a candidate list; `Disable::Liveness::Fn` keeps every
	// module the compiled tree still imports or references and returns nothing
	// when the gate is off, so the default selection set is unchanged.
	let Liveness = crate::Disable::Liveness::Fn(Out, &Resolved.Disabled);

	if !Liveness.is_empty() {
		Resolved.Disabled.extend(Liveness);
	}

	// The build driver supplies `LandBundleMode` (`bundled` or `modules`).
	// Bundled products must keep their static imports for Rolldown; applying
	// the modules-mode sequential loader would leave runtime dynamic imports
	// pointing at modules that are not in the bundle.
	let Bundled = matches!(
		Hosted::Environment::Read::String("LandBundleMode").as_deref().map(str::trim),

		Some(Value) if Value.eq_ignore_ascii_case("bundled")
	);

	ServerProduct {
		Bundled,

		Defines: match crate::Define::Rules::Fn(Store, Variant.as_deref()) {
			Ok(Each) => Each,

			Err(Cause) => {
				println!("refused\tfreeze rules: {Cause}");

				Vec::new()
			},
		},

		Drag: crate::Rewrite::Shapes::Drag::Extract::Fn(Out),

		Disable,

		DisableUIFixes,

		Contracts: Resolved.Contracts,

		Disabled: Resolved.Disabled,

		Configure_Selections: Resolved.Configure,

		Sequential_Selections: Resolved.Sequential,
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
		Resolved::ProductResolvedRow as Resolved,
		ServerProduct,
	},
	Substitute,
};
