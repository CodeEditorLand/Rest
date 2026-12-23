//! # Test::Codegen: OXC alone, without Rest's pipeline
//!
//! ## Contract
//!
//! - `GeneratesExtHostTypesWithoutTheTransform`: parses `extHostTypes.ts` with
//!   OXC and generates it directly, asserting the parse has no errors and the
//!   generated code exceeds 1,000 bytes.
//! - `GeneratesExtHostTypesWithTheTransform`: runs the same parse through
//!   `LibraryRest::Compiler::Transform::Fn` with the default compiler config
//!   while keeping the program borrowed, then generates it with OXC.
//! - Refuses a silent skip: a missing input file fails the test (mechanism:
//!   `expect`).
//!
//! ## Limits
//!
//! - Runs only on `extHostTypes.ts`; it does not run `actions.ts` or any other
//!   upstream module.
//! - Asserts only that the module parses, transforms and generates more than
//!   1,000 bytes; it does not compare the generated text.
//! - The two probes narrow a corrupted-AST report to OXC, the transform or the
//!   `Program<'_>` -> `Program<'static>` transmute; they do not fix it.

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

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_span::SourceType;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

/// `extHostTypes.ts` parses and generates through OXC alone.
#[test]
fn GeneratesExtHostTypesWithoutTheTransform() {
	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, &Text, SourceType::ts());

	assert!(
		!Parsed.diagnostics.has_errors(),
		"the module parses: {:?}",
		Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
	);

	let Generated = Codegen::new().build(&Parsed.program);

	assert!(
		Generated.code.len() > 1_000,
		"the module generates: {} bytes",
		Generated.code.len()
	);
}

/// `extHostTypes.ts` parses, transforms and generates with the program kept
/// borrowed, isolating the transformer from the transmute.
#[test]
fn GeneratesExtHostTypesWithTheTransform() {
	use LibraryRest::Configuration;

	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let mut Parsed =
		Syntactic::TypeScript::Parse::Fn(&Allocator, &Text, SourceType::ts());

	assert!(
		!Parsed.diagnostics.has_errors(),
		"the module parses: {:?}",
		Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
	);

	let Config = Configuration::Compiler::Struct::default();

	let Transform = Configuration::Transform::Struct::Fn(&Config);

	LibraryRest::Compiler::Transform::Fn(
		&Allocator,
		&mut Parsed.program,
		"extHostTypes.ts",
		SourceType::ts(),
		&Transform,
	)
	.expect("the module transforms");

	let Generated = Codegen::new().build(&Parsed.program);

	assert!(
		Generated.code.len() > 1_000,
		"the transformed module generates: {} bytes",
		Generated.code.len()
	);
}
