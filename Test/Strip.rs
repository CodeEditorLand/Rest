//! # Test::Strip: the import is a node, the edit is its bytes
//!
//! ## What this is
//!
//! The CSS import rewrite and the dangling source-map removal, asserted on the
//! exact text they produce.
//!
//! ## Why it exists
//!
//! The regex these replace matched a quoted `.css` string anywhere, including
//! inside a call, and could not tell a side-effect import from one with
//! bindings. The tests below pin that boundary: only the side-effect form is
//! rewritten, and everything else is returned as `None` rather than edited.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the whole emitted text is compared.
//! - A source-map removal with a live sibling: `MapExists` must keep the
//!   comment.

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

#[test]
fn JavaScriptImportIsLeftAlone() {
	assert_eq!(
		Strip::CSS("import './a.js';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

#[test]
fn ImportWithBindingsIsLeftAlone() {
	assert_eq!(
		Strip::CSS("import * as Styles from './a.css';\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

#[test]
fn CssStringInACallIsLeftAlone() {
	assert_eq!(
		Strip::CSS("load('./a.css');\n", "Module.js")
			.expect("the module parses"),
		None
	);
}

#[test]
fn ParseErrorIsRefused() {
	assert!(Strip::CSS("import {", "Module.js").is_err());
}

#[test]
fn DanglingSourceMapCommentIsRemoved() {
	assert_eq!(
		Strip::SourceMap("code();\n//# sourceMappingURL=main.js.map\n", false),
		Some("code();\n".to_string())
	);
}

#[test]
fn SourceMapCommentStaysWhenTheMapExists() {
	assert_eq!(
		Strip::SourceMap("code();\n//# sourceMappingURL=main.js.map\n", true),
		None
	);
}

#[test]
fn ModuleWithoutACommentIsLeftAlone() {
	assert_eq!(Strip::SourceMap("code();\n", false), None);
}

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

#[test]
fn InlineCssEmbedsTheStylesheet() {
	let Outcome = Strip::CSSInline("import './a.css';\n", "Module.js", &Found)
		.expect("the module parses")
		.expect("the import is present");

	assert!(Outcome.contains("document.createElement('style')"));

	assert!(Outcome.contains("\"body { color: red; }\\n\""));

	assert!(!Outcome.contains("_LOAD_CSS_WORKER"));
}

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

#[test]
fn NoCssImportIsUnchanged() {
	assert_eq!(
		Strip::CSSInline("const a = 1;\n", "Module.js", &Found)
			.expect("the module parses"),
		None
	);
}

#[test]
fn QuotesInTheStylesheetAreEscaped() {
	let Quotes = |_:&str| Some("a::after { content: \"x\"; }".to_string());

	let Outcome = Strip::CSSInline("import './a.css';\n", "Module.js", &Quotes)
		.expect("the module parses")
		.expect("the import is present");

	assert!(Outcome.contains("\\\"x\\\""));
}
