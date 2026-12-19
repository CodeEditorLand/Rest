//! # Test::Sequential: a barrel becomes a loader, and only when unbundled
//!
//! ## Contract
//!
//! - Suite over `Sequential::Fn(<Text>, <Bundled>) -> Result<Outcome,
//!   Vec<String>>`: a barrel of two side-effect imports becomes the generated
//!   loader with its marker, the `await import` calls, the `main` re-export and
//!   the progress message; a bundled barrel and a module with no side-effect
//!   imports are `Unchanged`; a bound import is not a side effect; a parse
//!   error is `Err`.
//! - `MUST` rewrite only side-effect imports: a bound import stays untouched
//!   (mechanism: `Imports` collection).
//! - `MUST` return parse diagnostics as `Err` (mechanism: `Result<_,
//!   Vec<String>>`).
//!
//! ## Limits
//!
//! - Uses a two-import barrel and one bound-import fixture; other module shapes
//!   are not exercised.
//! - Does not test `Sequential::Selected`, `Witness` or a module matched by
//!   suffix.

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

use Rest::Sequential;

/// A barrel of two side-effect imports.
const Barrel:&str = concat!("import './a.js';\n", "import './b.js';\n",);

/// A side-effect barrel becomes the marked loader with each import awaited and
/// the `main` re-export.
#[test]
fn BarrelBecomesALoader() {
	let Outcome = Sequential::Fn(Barrel, false).expect("the module parses");

	let Text = match Outcome {
		Sequential::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Sequential::Marker));

	assert!(Text.contains("const _Imports = [\"./a.js\",\"./b.js\"];"));

	assert!(Text.contains("await import(_Imports[_i])"));

	assert!(Text.contains(
		"export { main } from \"./electron-browser/desktop.main.js\";"
	));

	assert!(Text.contains("modules sequentially"));
}

/// A bundled barrel is left `Unchanged`.
#[test]
fn BundledIsSkipped() {
	assert_eq!(
		Sequential::Fn(Barrel, true).expect("the module parses"),
		Sequential::Outcome::Unchanged
	);
}

/// A module with no side-effect imports is `Unchanged`.
#[test]
fn NoSideEffectImportsIsUnchanged() {
	assert_eq!(
		Sequential::Fn("const a = 1;\n", false).expect("the module parses"),
		Sequential::Outcome::Unchanged
	);
}

/// A bound import is not rewritten; only the side-effect import is awaited.
#[test]
fn BoundImportIsNotASideEffect() {
	let Bound = concat!("import { A } from './a.js';\n", "import './b.js';\n",);

	let Outcome = Sequential::Fn(Bound, false).expect("the module parses");

	match Outcome {
		Sequential::Outcome::Rewritten(Each) => {
			assert!(Each.contains("const _Imports = [\"./b.js\"];"));

			assert!(Each.contains("await import(_Imports[_i])"));

			assert!(!Each.contains("\"./a.js\""));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// A parse error is returned as `Err`.
#[test]
fn ParseErrorIsRefused() {
	assert!(Sequential::Fn("import ", false).is_err());
}
