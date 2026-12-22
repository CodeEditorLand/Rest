//! # Test::Effective: the upstream value, and the origin of the one in force
//!
//! ## Contract
//!
//! - Suite over `Configuration::Effective::Fn(<Editor>)` and `Resolve`: the
//!   pinned `tsconfig` declares `ES2024`, `nodenext`, `useDefineForClassFields:
//!   false`, `sourceMap: false` and `removeComments: false`; an explicit
//!   `ESNext` is recorded as `Origin::Override`, inheriting upstream is
//!   `Origin::Inherited`, and `Compiler::Struct::From` inherits the pinned
//!   profile while the standalone default remains `esnext`.
//! - Refuses a missing tree as an empty configuration: `Fn` returns `None`
//!   (mechanism: `Option`).
//! - `MUST NOT` guess a setting the file does not declare from a default.
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree at
//!   `../../Dependency/Microsoft/Dependency/Editor` and asserts its current
//!   values; an upstream change fails the suite.
//! - Covers only the fields asserted here, not the whole `tsconfig` surface.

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

use LibraryRest::Configuration::Effective;

/// The pinned Editor tree, relative to this crate.
fn Editor() -> std::path::PathBuf {
	std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

/// The pinned upstream `tsconfig` declares `ES2024`, `nodenext` and the
/// expected boolean options.
#[test]
fn PinnedUpstreamDeclaresES2024() {
	let Declared = Effective::Fn(&Editor()).expect("the pinned tsconfig reads");

	assert_eq!(
		Declared.Target.as_deref(),
		Some("ES2024"),
		"the pinned base declares its target"
	);

	assert_eq!(Declared.Module.as_deref(), Some("nodenext"));

	assert_eq!(Declared.UseDefineForClassFields, Some(false));

	assert_eq!(Declared.SourceMap, Some(false));

	assert_eq!(Declared.RemoveComments, Some(false));
}

/// An explicit `ESNext` is recorded as `Origin::Override` against the declared
/// `ES2024`.
#[test]
fn RestDefaultIsRecordedAsAnOverride() {
	let Declared = Effective::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Resolved = Effective::Resolve(
		Declared.Target.clone(),
		Some("ESNext".to_string()),
		"ESNext",
	);

	assert_eq!(Resolved.Value, "ESNext");

	assert_eq!(Resolved.Origin, Effective::Origin::Override);

	assert_eq!(Resolved.Declared.as_deref(), Some("ES2024"));
}

/// Passing no override inherits `ES2024` with `Origin::Inherited`.
#[test]
fn InheritingTheUpstreamValueIsNotAnOverride() {
	let Declared = Effective::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Resolved = Effective::Resolve(Declared.Target.clone(), None, "ESNext");

	assert_eq!(Resolved.Value, "ES2024");

	assert_eq!(Resolved.Origin, Effective::Origin::Inherited);
}

/// A nonexistent editor root returns `None` rather than an empty config.
#[test]
fn AbsentTreeIsNotAnEmptyConfiguration() {
	assert_eq!(
		Effective::Fn(std::path::Path::new("/nonexistent/editor")),
		None
	);
}

/// The compile stage inherits the pinned values instead of its own default.
#[test]
fn CompilerOptionsInheritThePinnedProfile() {
	let Declared = Effective::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Compiler =
		LibraryRest::Configuration::Compiler::Struct::From(&Declared);

	assert_eq!(
		Compiler.Target, "es2024",
		"the stage reads the source, not its own default"
	);

	assert_eq!(Compiler.Module, "nodenext");

	assert!(!Compiler.SourceMap, "upstream declares sourceMap: false");

	assert!(Compiler.ExperimentalDecorators);

	assert!(!Compiler.UseDefineForClassFields);

	assert_eq!(
		Compiler.ModuleFormat,
		LibraryRest::Configuration::ModuleFormat::Enum::EsModule
	);

	assert!(Compiler.Comments, "upstream declares removeComments: false");
}

/// A standalone invocation keeps its own default, deliberately.
#[test]
fn StandaloneDefaultIsUnchanged() {
	assert_eq!(
		LibraryRest::Configuration::Compiler::Struct::default().Target,
		"esnext"
	);
}
