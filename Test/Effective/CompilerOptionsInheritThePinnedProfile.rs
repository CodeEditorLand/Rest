//! # Test::Effective::CompilerOptionsInheritThePinnedProfile: the compile stage inherits the pinned values instead of its own default

/// The compile stage inherits the pinned values instead of its own default.
#[test]
pub fn Fn() {
	let Declared =
		Effective::Fn::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Compiler =
		LibraryRest::Configuration::Request::Compiler::RequestCompilerRow::From(
			&Declared,
		);

	assert_eq!(
		Compiler.Target, "es2024",
		"the stage reads the source, not its own default"
	);

	assert_eq!(Compiler.Module, "nodenext");

	assert!(!Compiler.SourceMap, "upstream declares sourceMap: false");

	assert!(Compiler.ExperimentalDecorators);

	assert!(!Compiler.UseDefineForClassFields);

	assert_eq!(
		Compiler.ModuleFormat,

		LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule
	);

	assert!(Compiler.Comments, "upstream declares removeComments: false");
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
