//! # Test::Patch::Fn::EmptyEditSetReturnsTheSource: an empty edit set returns the source unchanged

/// An empty edit set returns the source unchanged.
#[test]
pub fn Fn() {
	let Source = "unchanged";

	assert_eq!(Patch::Fn::Fn(&Source, &[]), Ok(Source.to_string()));
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
