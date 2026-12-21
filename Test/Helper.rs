//! # Test::Helper: the decorator helpers are inlined, not imported
//!
//! ## Contract
//!
//! - Suite over `Compiler::Struct::Compile` of the real fixture
//!   `Test/Helper/Service.ts`: the emitted JavaScript equals the golden
//!   `Test/Helper/Service.js`, contains no `oxc-project` import, leaves no `as
//!   default` export, defines `_decorate` and `_decorateParam` with their
//!   parameter lists, and calls `_decorate([`.
//! - `MUST NOT` check presence by name alone: the assertions match full
//!   signatures so `_decoratee` cannot pass as `_decorate` (mechanism:
//!   `Code.contains` with parameter text).
//! - `MUST NOT` use a fixture that exists only as a string: the source is a
//!   `.ts` file and the emitted `.js` is written under
//!   `CARGO_TARGET_TMPDIR/Helper/Service.js` so it can be read afterwards.
//!
//! ## Limits
//!
//! - Covers only the `Service.ts` fixture and the two decorator helpers it
//!   uses; other OXC helpers are not exercised.
//! - The golden file is the whole expectation: any change in emitter output for
//!   the fixture fails the comparison.
//!
//! Because: OXC emits imports of `@oxc-project/runtime/helpers/...`, which
//! exists in no `node_modules` here, so Rest inlines each helper definition.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Rest::{Compiler, Configuration};

/// The fixture, as a real file beside this test.
fn Fixture() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Test")
		.join("Helper")
		.join("Service.ts")
}

/// Where the emitted JavaScript lands, so it can be inspected after a run.
fn Emitted() -> PathBuf {
	Path::new(env!("CARGO_TARGET_TMPDIR")).join("Helper").join("Service.js")
}

/// The CommonJS require form the server emitter also produces is inlined
/// rather than left as a `require` call inside ESM output.
#[test]
fn InlinesRequireFormOfRuntimeHelpers() {
	let Code = "var _decorateParam = require(\"@oxc-project/runtime/helpers/decorateParam\");\nclass Service {}\n".to_string();

	let Out = Configuration::Inline::Runtime::Fn(Code);

	assert!(
		!Out.contains("oxc-project"),
		"no helper require remains: {Out}"
	);

	assert!(
		Out.contains("function _decorateParam(paramIndex"),
		"the parameter-decorator helper is defined: {Out}"
	);
}

/// Compiling `Service.ts` inlines the decorator helpers and matches the
/// golden emitted module.
#[test]
fn InlinesTheDecoratorHelpers() {
	let Source = Fixture();

	let Text =
		std::fs::read_to_string(&Source).expect("the fixture is readable");

	let Output = Emitted();

	std::fs::create_dir_all(Output.parent().expect("the output has a parent"))
		.expect("the output directory is created");

	Compiler::Struct::Fn(Configuration::Compiler::Struct::default())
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
