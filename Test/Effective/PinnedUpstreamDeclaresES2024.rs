//! # Test::Effective::PinnedUpstreamDeclaresES2024: the pinned upstream `tsconfig` declares `ES2024`, `nodenext` and the expected boolean options

/// The pinned upstream `tsconfig` declares `ES2024`, `nodenext` and the
/// expected boolean options.
#[test]
pub fn Fn() {
	let Declared =
		Effective::Fn::Fn(&Editor()).expect("the pinned tsconfig reads");

	assert_eq!(
		Declared.Target.as_deref(),
		Some("ES2024"),
		"the pinned base declares its target"
	);

	assert_eq!(Declared.Module.as_deref(), Some("nodenext"));

	assert_eq!(Declared.UseDefineForClassFields, Some(false));

	assert_eq!(Declared.SourceMap, Some(false));

	assert_eq!(Declared.RemoveComments, Some(false));
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
