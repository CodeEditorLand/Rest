//! # Test::Codegen: OXC alone, without Rest's pipeline
//!
//! ## What this is
//!
//! Parses one upstream module and generates it with OXC directly - no
//! transform, no `Parsed::Struct`, no lifetime extension.
//!
//! ## Why it exists
//!
//! `extHostTypes.ts` and `actions.ts` both abort inside `oxc_codegen` on values
//! that cannot come from the source: a template literal whose `quasis` length
//! reads as 1,038,358,760, and a member expression whose property contains a
//! byte the file does not contain. Both look like corrupted AST memory.
//!
//! There are two candidates: an OXC defect, or Rest's own
//! `Program<'_>` -> `Program<'static>` transmute in `Compiler::Parse`. This
//! test removes Rest's pipeline from the question. If it aborts, the fault is
//! OXC's and the transmute is innocent; if it passes, the transmute is the
//! suspect.
//!
//! ## What it refuses
//!
//! - A silent skip: a missing input file fails the test rather than passing it.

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
use oxc_parser::Parser;
use oxc_span::SourceType;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

#[test]
fn GeneratesExtHostTypesWithoutTheTransform() {
	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, &Text, SourceType::ts()).parse();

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

/// The same module through the transform, still without the transmute.
///
/// ## Why it exists
///
/// The first test proves OXC alone is innocent. Two candidates remain for the
/// corrupted AST: Rest's `Program<'static>` transmute, or the transform step
/// that mutates the program. This test adds the transform and keeps the
/// program borrowed, so a pass here indicts the transmute and a failure
/// indicts the transformer.
#[test]
fn GeneratesExtHostTypesWithTheTransform() {
	use Rest::Configuration;

	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let mut Parsed = Parser::new(&Allocator, &Text, SourceType::ts()).parse();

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

	Rest::Compiler::Transform::Fn(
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
