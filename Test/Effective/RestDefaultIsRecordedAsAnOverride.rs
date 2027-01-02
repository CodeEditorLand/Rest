//! # Test::Effective::RestDefaultIsRecordedAsAnOverride: an explicit `ESNext` is recorded as `Origin::Override` against the declared `ES2024`

/// An explicit `ESNext` is recorded as `Origin::Override` against the declared
/// `ES2024`.
#[test]
pub fn Fn() {
	let Declared =
		Effective::Fn::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Resolved = Effective::Resolve::Fn(
		Declared.Target.clone(),
		Some("ESNext".to_string()),
		"ESNext",
	);

	assert_eq!(Resolved.Value, "ESNext");

	assert_eq!(
		Resolved.Origin,
		Effective::Model::Origin::ModelOriginEnum::Override
	);

	assert_eq!(Resolved.Declared.as_deref(), Some("ES2024"));
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
