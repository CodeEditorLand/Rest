//! # Test::Disable::TailWithoutSegmentIsNotOwned: a path ending in the same file name without a segment boundary is `NotOwned`

/// A path ending in the same file name without a segment boundary is
/// `NotOwned`.
#[test]
pub fn Fn() {
	assert_eq!(
		Disable::Fn::Fn(
			&Witness(),
			"vendor/update.contribution.js",
			"export function register() {}\n",
		),
		Disable::Outcome::DisableOutcomeEnum::NotOwned
	);
}

use LibraryRest::Disable;

use crate::Support::Witness::Fn as Witness;
