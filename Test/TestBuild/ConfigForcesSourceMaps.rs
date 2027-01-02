//! # Test::TestBuild::ConfigForcesSourceMaps: test compile policy forces source maps and readable output while keeping the product dialect and bounded worker count
//!
//! The test compile policy forces source maps and readable output while keeping
//! the product dialect; the worker count is bounded.

use LibraryRest::Test::Build::{Config, Jobs};

use super::Support;

#[test]
pub fn Fn() {
	let Product = Support::Config();

	let Test = Config::Fn(&Product);

	assert!(Test.SourceMap, "source maps are forced on for test modules");

	assert!(!Test.Minify, "test modules are never minified");

	assert!(!Test.Mangle, "test modules are never mangled");

	assert!(Test.Comments, "test comments are preserved");

	assert!(!Test.Generated, "test modules are not generated-tree output");

	// The product dialect is inherited, not replaced.
	assert_eq!(Test.Target, Product.Target);

	assert_eq!(Test.Module, Product.Module);

	assert_eq!(Test.ModuleFormat, Product.ModuleFormat);

	assert_eq!(Test.JSX, Product.JSX);

	assert_eq!(Test.ExperimentalDecorators, Product.ExperimentalDecorators);

	assert_eq!(Test.UseDefineForClassFields, Product.UseDefineForClassFields);

	// The caller's product config is untouched.
	assert!(!Product.SourceMap);

	let Fingerprint = Config::Fingerprint(&Test);

	assert_eq!(Fingerprint.len(), 64);

	assert_eq!(Fingerprint, Config::Fingerprint(&Config::Fn(&Product)));

	let mut Changed = Test.clone();

	Changed.Target = String::from("es2022");

	assert_ne!(
		Fingerprint,
		Config::Fingerprint(&Changed),
		"a target change changes the config digest"
	);

	let mut Changed = Test.clone();

	Changed.Minify = true;

	assert_ne!(
		Fingerprint,
		Config::Fingerprint(&Changed),
		"a minify change changes the config digest"
	);

	assert_eq!(
		Config::Module_Format(&Test),

		match Test.ModuleFormat {
			LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule => "esm",

			LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS => "cjs",

			LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::None => "preserve",

			LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::Amd => "amd",

			LibraryRest::Configuration::ModuleFormat::ConfigurationModuleFormat::Umd => "umd",
		}
	);

	let Available = Hosted::Execution::Environment::Available_Parallelism();

	let Default = Jobs::Fn_From(None);

	assert!(Default >= 1 && Default <= Available);

	for Raw in [Some("0"), Some("-3"), Some("garbage"), Some("   ")] {
		let Fallback = Jobs::Fn_From(Raw);

		assert!(Fallback >= 1 && Fallback <= Available);
	}

	assert_eq!(Jobs::Fn_From(Some("1")), 1);

	assert_eq!(Jobs::Fn_From(Some("999999")), Available);

	assert!(Jobs::Fn_From(Some("2")) <= Available.min(2));
}
