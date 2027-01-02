//! # Test::Realize::Sequential::BundledBarrelIsUnchanged: a bundled barrel is `Unchanged`

/// A bundled barrel is `Unchanged`.
#[test]
pub fn Fn() {
	let Outcome = Realize::Fn::Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\n",
		&Realize::Context::RealizeContextRow {
			Bundled: true,

			Configure: &LibraryRest::Configure::Witness::Fn(),

			Contracts: &Contracts(),

			Defines: &[],

			Disable: &LibraryRest::Disable::Witness::Fn(),

			Drag: None,

			MapExists: false,

			Sequential: &LibraryRest::Sequential::Witness::Fn(),

			Services: &[],

			Skip: false,

			SkipUI: false,
		},
	);

	assert_eq!(Outcome, Realize::Outcome::RealizeOutcomeEnum::Unchanged);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
