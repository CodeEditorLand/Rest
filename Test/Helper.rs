//! # Test::Helper: the decorator helpers are inlined, not imported
//!
//! ## What this is
//!
//! Compiles `Test/Helper/Service.ts` - a real TypeScript file, read from disk -
//! and asserts what the emitted JavaScript contains: no import of the helper
//! package, the helper definitions present under the names the emitter calls,
//! and no export left behind.
//!
//! ## Why it exists
//!
//! OXC emits `import _decorate from "@oxc-project/runtime/helpers/decorate"`,
//! and that package exists in no `node_modules` here. Rest replaces each import
//! with the helper's own definition, so the emitted module carries what it
//! uses.
//!
//! Every property below has failed at least once while being built, and each
//! failure was invisible to `cargo check`:
//!
//! - the file-based variant emitted a **bare** specifier (`_oxc_helpers/...`),
//!   which ESM resolves as a package name and cannot find;
//! - the inlined variant left esbuild's trailing `export { _name as default }`
//!   in place, which is a duplicate `default` the moment two helpers land in
//!   one module;
//! - the rename arithmetic was off by one, emitting `function _decoratee(`.
//!
//! ## What it refuses
//!
//! - A presence check that a wrong name would satisfy: the assertions match the
//!   full signature, so `_decoratee` cannot pass as `_decorate`.
//! - A fixture that only exists as a string: the source is a `.ts` file in this
//!   directory, and the emitted `.js` is written under `CARGO_TARGET_TMPDIR` so
//!   it can be read afterwards.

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

#[test]
fn InlinesTheDecoratorHelpers() {
	let Source = Fixture();

	let Text =
		std::fs::read_to_string(&Source).expect("the fixture is readable");

	let Output = Emitted();

	std::fs::create_dir_all(Output.parent().expect("the output has a parent"))
		.expect("the output directory is created");

	let Compiler =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	Compiler
		.Compile("Service.ts", Text, &Output)
		.expect("the decorated module compiles");

	let Code = std::fs::read_to_string(&Output)
		.expect("the emitted module is readable");

	// The golden file is the whole expectation: any change in what the emitter
	// produces for this fixture shows up here, not only the three properties
	// that have failed before.
	let Golden = std::fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Test")
			.join("Helper")
			.join("Service.js"),
	)
	.expect("the golden module is readable");

	assert_eq!(
		Code,
		Golden,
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
