//! # Test::Sequential: a barrel becomes a loader, and only when unbundled
//!
//! ## What this is
//!
//! `Sequential::Fn` over a barrel of side-effect imports: the generated loader,
//! the bundled skip, a module with no side-effect imports, and a bound import
//! that must not be treated as one.
//!
//! ## Why it exists
//!
//! Rewriting the barrel in a bundled profile breaks the bundler's static graph
//! and ships a fraction of the stylesheet, which is a regression that looks
//! like a performance win. `BundledIsSkipped` is that guard asserted.
//!
//! ## What it refuses
//!
//! - A rewrite that drops an import: every specifier is asserted present.
//! - A bound import counted as a side effect.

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

	assert!(Text.contains("await import('./a.js')"));

	assert!(Text.contains("await import('./b.js')"));

	assert!(Text.contains(
		"export { main } from './electron-browser/desktop.main.js';"
	));

	assert!(Text.contains("Loading 2 modules sequentially"));
}

#[test]
fn BundledIsSkipped() {
	assert_eq!(
		Sequential::Fn(Barrel, true).expect("the module parses"),
		Sequential::Outcome::Unchanged
	);
}

#[test]
fn NoSideEffectImportsIsUnchanged() {
	assert_eq!(
		Sequential::Fn("const a = 1;\n", false).expect("the module parses"),
		Sequential::Outcome::Unchanged
	);
}

#[test]
fn BoundImportIsNotASideEffect() {
	let Bound = concat!("import { A } from './a.js';\n", "import './b.js';\n",);

	let Outcome = Sequential::Fn(Bound, false).expect("the module parses");

	match Outcome {
		Sequential::Outcome::Rewritten(Each) => {
			assert!(Each.contains("await import('./b.js')"));

			assert!(!Each.contains("await import('./a.js')"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn ParseErrorIsRefused() {
	assert!(Sequential::Fn("import ", false).is_err());
}
