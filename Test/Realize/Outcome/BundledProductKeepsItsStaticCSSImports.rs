//! # Test::Realize::Outcome::BundledProductKeepsItsStaticCSSImports: a bundled product keeps its static CSS import as `NotOwned`

/// A bundled product keeps its static CSS import as `NotOwned`.
#[test]
pub fn Fn() {
	let Outcome = Realize::Fn::Fn(
		"vs/editor/common/theme.js",
		"import './theme.css';\n",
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

	assert_eq!(
		Outcome,
		Realize::Outcome::RealizeOutcomeEnum::NotOwned,
		"a bundled product keeps the static import for the bundler"
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
