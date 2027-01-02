//! # Test::Realize::Support::Fn: realise one module with no sibling map

/// Realise one module with no sibling map.
pub fn Fn(Module: &str, Text: &str) -> Realize::Outcome::RealizeOutcomeEnum {
	Realize::Fn::Fn(
		Module,
		Text,
		&Realize::Context::RealizeContextRow {
			Bundled: false,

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
	)
}

use LibraryRest::{Realize, Substitute};

use crate::Support::Contracts::Fn as Contracts;
