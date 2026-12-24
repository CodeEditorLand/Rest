/// Compiling `Service.ts` inlines the decorator helpers and matches the
/// golden emitted module.
#[test]
pub fn Fn() {
	let Source = Fixture();

	let Text =
		std::fs::read_to_string(&Source).expect("the fixture is readable");

	let Output = Emitted();

	std::fs::create_dir_all(Output.parent().expect("the output has a parent"))
		.expect("the output directory is created");

	Compiler::Struct::Fn(Configuration::Request::Compiler::Struct::default())
		.Compile("Service.ts", Text, &Output)
		.expect("the decorated module compiles");

	let Code = std::fs::read_to_string(&Output)
		.expect("the emitted module is readable");

	// The golden file is the whole expectation: any change in what the emitter
	// produces for this fixture shows up here, not only the three properties
	// that have failed before.

	assert_eq!(
		Code,
		std::fs::read_to_string(
			Path::new(env!("CARGO_MANIFEST_DIR"))
				.join("Test")
				.join("Helper")
				.join("Service.js"),
		)
		.expect("the golden module is readable"),
		"the emitted module matches the golden, see {} and \
		 Test/Helper/Service.js",
		Output.display()
	);

	// Nothing may reference the package that does not exist.
	assert!(
		!Code.contains("oxc-project"),
		"no helper import remains, see {}",
		Output.display()
	);

	// Inlining two helpers into one module must not leave an export behind.
	assert!(
		!Code.contains("as default"),
		"no default export is left inlined, see {}",
		Output.display()
	);

	// The definitions are present under the names the emitter calls, matched
	// with their parameter lists so a mangled name cannot satisfy this.
	assert!(
		Code.contains("function _decorate(decorators"),
		"the class-decorator helper is defined, see {}",
		Output.display()
	);

	assert!(
		Code.contains("function _decorateParam(paramIndex"),
		"the parameter-decorator helper is defined, see {}",
		Output.display()
	);

	// And the module still calls them.
	assert!(
		Code.contains("_decorate(["),
		"the helper is applied, see {}",
		Output.display()
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Inline;

use crate::Support::Fixture::Fn as Fixture;
use crate::Support::Emitted::Fn as Emitted;
