//! # Test::Effective::InheritingTheUpstreamValueIsNotAnOverride: passing no override inherits `ES2024` with `Origin::Inherited`

/// Passing no override inherits `ES2024` with `Origin::Inherited`.
#[test]
pub fn Fn() {
	let Declared =
		Effective::Fn::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Resolved =
		Effective::Resolve::Fn(Declared.Target.clone(), None, "ESNext");

	assert_eq!(Resolved.Value, "ES2024");

	assert_eq!(
		Resolved.Origin,
		Effective::Model::Origin::ModelOriginEnum::Inherited
	);
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
