//! # Test::Helper::InlinesTheDecoratorHelpers: compiling `Service.ts` inlines the decorator helpers: the emitted module is deterministic, imports no missing helper package and leaves no default export

/// Compiling `Service.ts` inlines the decorator helpers: the emitted module
/// is deterministic, imports no missing helper package, leaves no default
/// export behind, defines the helpers with their parameter lists and calls
/// them.
#[test]
pub fn Fn() {
	let Source = Fixture();

	let Text =
		std::fs::read_to_string(&Source).expect("the fixture is readable");

	let Output = Emitted();

	std::fs::create_dir_all(Output.parent().expect("the output has a parent"))
		.expect("the output directory is created");

	let Compile = |Destination: &Path| {
		Compiler::RestCompiler::Fn(
			Configuration::Request::Compiler::RequestCompilerRow::default(),
		)
		.Compile("Service.ts", Text.clone(), Destination)
		.expect("the decorated module compiles");

		std::fs::read_to_string(Destination)
			.expect("the emitted module is readable")
	};

	let Code = Compile(&Output);

	// Compilation is deterministic: a second emission is byte-identical.
	let Again = Output.with_file_name("Service-again.js");

	assert_eq!(Code, Compile(&Again));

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

use LibraryRest::{Compiler, Configuration, Inline};

use crate::Support::{Emitted::Fn as Emitted, Fixture::Fn as Fixture};
