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
		Parsed.errors.is_empty(),
		"the module parses: {:?}",
		Parsed
			.errors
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
