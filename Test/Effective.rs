//! # Test::Effective: the upstream value, and the origin of the one in force
//!
//! ## What this is
//!
//! `Configuration::Effective` against the pinned Editor tree: the declared
//! target and module, and the three ways a value can be in force.
//!
//! ## Why it exists
//!
//! Rest's standalone default is `ESNext`; pinned upstream declares `ES2024`.
//! Both may be right, but only one of them is a decision. The test asserts the
//! difference is recorded as an override, not silently equal.
//!
//! ## What it refuses
//!
//! - A missing tree treated as an empty configuration: `Fn` answers `None`.
//! - A setting the file does not declare guessed from a default.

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

use Rest::Configuration::Effective;

/// The pinned Editor tree, relative to this crate.
fn Editor() -> std::path::PathBuf {
	std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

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

#[test]
fn InheritingTheUpstreamValueIsNotAnOverride() {
	let Declared = Effective::Fn(&Editor()).expect("the pinned tsconfig reads");

	let Resolved = Effective::Resolve(Declared.Target.clone(), None, "ESNext");

	assert_eq!(Resolved.Value, "ES2024");

	assert_eq!(Resolved.Origin, Effective::Origin::Inherited);
}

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

	let Compiler = Rest::Configuration::Compiler::Struct::From(&Declared);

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
		Rest::Configuration::ModuleFormat::Enum::EsModule
	);

	assert!(Compiler.Comments, "upstream declares removeComments: false");
}

/// A standalone invocation keeps its own default, deliberately.
#[test]
fn StandaloneDefaultIsUnchanged() {
	let Standalone = Rest::Configuration::Compiler::Struct::default();

	assert_eq!(Standalone.Target, "esnext");
}
