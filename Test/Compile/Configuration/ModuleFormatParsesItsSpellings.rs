//! # Test::Compile::Configuration::ModuleFormatParsesItsSpellings: `ModuleFormat::ConfigurationModuleFormat::Parse` maps the pinned spellings and `As_str` renders `EsModule` as `"esmodule"`

/// `ModuleFormat::ConfigurationModuleFormat::Parse` maps the pinned spellings
/// and `As_str` renders `EsModule` as `"esmodule"`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configuration::ModuleFormat::ConfigurationModuleFormat::Parse("esm"),
		Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule
	);

	assert_eq!(
		Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(
			"nodenext"
		),
		Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule,
		"the pinned module spelling is ESM for this tree"
	);

	assert_eq!(
		Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(
			"CommonJS"
		),
		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(
			"something else"
		),
		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule
			.As_str(),
		"esmodule"
	);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
