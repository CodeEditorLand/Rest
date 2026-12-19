//! # Test::Strip: the import is a node, the edit is its bytes
//!
//! ## Contract
//!
//! - Suite over
//!   `Strip::CSS(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`:
//!   every side-effect `.css` import becomes the loader call, a JavaScript
//!   import, a bound CSS import and a `.css` string in a call are left `None`,
//!   and a parse error is `Err`.
//! - Suite over `Strip::SourceMap(<Text>, <MapExists>) -> Option<String>`: a
//!   dangling source-map comment is removed, a comment whose map exists is
//!   kept, a module without a comment is `None`, and a comment-only module
//!   becomes one newline.
//! - Suite over `Strip::CSSInline(<Text>, <FilePath>, <Read>)`: a found
//!   stylesheet is embedded as a `style` element with its quotes escaped, a
//!   missing stylesheet falls back to the loader call, and no CSS import is
//!   `None`.
//! - `MUST NOT` rewrite an import with bindings or a `.css` string outside an
//!   import (mechanism: the import declaration's `specifiers` match).
//!
//! ## Limits
//!
//! - Uses synthetic module text; no real stylesheet or module is read.
//! - Does not test a `.css` import inside a block, nor the `//@` source-map
//!   spelling.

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

use Rest::Strip;

/// A side-effect CSS import becomes the loader call.
#[test]
fn SideEffectCssImportBecomesALoaderCall() {
	let Outcome = Strip::CSS("import './a.css';\n", "Module.js")
		.expect("the module parses");

	assert_eq!(
		Outcome,
		Some(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\",import.meta.url).pathname);\n"
				.to_string()
		)
	);
}

/// Every side-effect CSS import is rewritten, leaving other statements.
#[test]
fn EveryCssImportIsRewritten() {
	let Outcome = Strip::CSS(
		"import './a.css';\nimport './b.css';\nconst X = 1;\n",
		"Module.js",
	)
	.expect("the module parses");

	let Expected = concat!(
		"window._LOAD_CSS_WORKER?.(new \
		 URL(\"./a.css\",import.meta.url).pathname);\n",
		"window._LOAD_CSS_WORKER?.(new \
		 URL(\"./b.css\",import.meta.url).pathname);\n",
		"const X = 1;\n",
	);

	assert_eq!(Outcome, Some(Expected.to_string()));
}

/// A JavaScript import is left `None`.
#[test]
fn JavaScriptImportIsLeftAlone() {
	assert_eq!(
		Strip::CSS("import './a.js';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

/// A CSS import with bindings is left `None`.
#[test]
fn ImportWithBindingsIsLeftAlone() {
	assert_eq!(
		Strip::CSS("import * as Styles from './a.css';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

/// A `.css` string inside a call is left `None`.
#[test]
fn CssStringInACallIsLeftAlone() {
	assert_eq!(
		Strip::CSS("load('./a.css');\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

/// A parse error is returned as `Err`.
#[test]
fn ParseErrorIsRefused() {
	assert!(Strip::CSS("import {", "Module.js").is_err());
}

/// A dangling source-map comment is removed with its line.
#[test]
fn DanglingSourceMapCommentIsRemoved() {
	assert_eq!(
		Strip::SourceMap("code();\n//# sourceMappingURL=main.js.map\n", false),
		Some("code();\n".to_string())
	);
}

/// A source-map comment whose map exists is kept.
#[test]
fn SourceMapCommentStaysWhenTheMapExists() {
	assert_eq!(
		Strip::SourceMap("code();\n//# sourceMappingURL=main.js.map\n", true),
		None
	);
}

/// A module with no source-map comment is `None`.
#[test]
fn ModuleWithoutACommentIsLeftAlone() {
	assert_eq!(Strip::SourceMap("code();\n", false), None);
}

/// A comment-only module becomes a single newline.
#[test]
fn CommentOnlyModuleBecomesOneNewline() {
	assert_eq!(
		Strip::SourceMap("//# sourceMappingURL=main.js.map\n", false),
		Some("\n".to_string())
	);
}

/// A reader that finds one stylesheet.
fn Found(_Specifier:&str) -> Option<String> {
	Some("body { color: red; }\n".to_string())
}

/// A reader that finds nothing.
fn Missing(_Specifier:&str) -> Option<String> { None }

/// A found stylesheet is embedded in a `style` element instead of the loader.
#[test]
fn InlineCssEmbedsTheStylesheet() {
	let Outcome = Strip::CSSInline("import './a.css';\n", "Module.js", &Found)
		.expect("the module parses")
		.expect("the import is present");

	assert!(Outcome.contains("document.createElement('style')"));

	assert!(Outcome.contains("\"body { color: red; }\\n\""));

	assert!(!Outcome.contains("_LOAD_CSS_WORKER"));
}

/// A missing stylesheet falls back to the loader call.
#[test]
fn MissingStylesheetFallsBackToTheLoader() {
	let Outcome =
		Strip::CSSInline("import './a.css';\n", "Module.js", &Missing)
			.expect("the module parses")
			.expect("the import is present");

	assert!(Outcome.contains(
		"window._LOAD_CSS_WORKER?.(new \
		 URL(\"./a.css\",import.meta.url).pathname);"
	));
}

/// A module with no CSS import is `None`.
#[test]
fn NoCssImportIsUnchanged() {
	assert_eq!(
		Strip::CSSInline("const a = 1;\n", "Module.js", &Found)
			.expect("the module parses"),
		None
	);
}

/// Quotes in the embedded stylesheet are escaped in the emitted string.
#[test]
fn QuotesInTheStylesheetAreEscaped() {
	let Quotes = |_:&str| Some("a::after { content: \"x\"; }".to_string());

	let Outcome = Strip::CSSInline("import './a.css';\n", "Module.js", &Quotes)
		.expect("the module parses")
		.expect("the import is present");

	assert!(Outcome.contains("\\\"x\\\""));
}
