use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `ModuleFormat::Enum::Parse` maps the pinned spellings and `As_str` renders
/// `EsModule` as `"esmodule"`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("esm"),
		Configuration::ModuleFormat::Enum::EsModule
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("nodenext"),
		Configuration::ModuleFormat::Enum::EsModule,
		"the pinned module spelling is ESM for this tree"
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("CommonJS"),
		Configuration::ModuleFormat::Enum::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("something else"),
		Configuration::ModuleFormat::Enum::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::EsModule.As_str(),
		"esmodule"
	);
}
