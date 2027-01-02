//! # Test::Codegen::GeneratesExtHostTypesWithTheTransform: `extHostTypes.ts` parses, transforms and generates with the program kept borrowed, isolating the transformer from the transmute

/// `extHostTypes.ts` parses, transforms and generates with the program kept
/// borrowed, isolating the transformer from the transmute.
#[test]
pub fn Fn() {
	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let mut Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		SourceType::ts(),
	);

	assert!(
		!Parsed.diagnostics.has_errors(),
		"the module parses: {:?}",
		Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
	);

	let Config =
		Configuration::Request::Compiler::RequestCompilerRow::default();

	let Transform =
		Configuration::Stage::Transform::StageTransform::Fn(&Config);

	LibraryRest::Compiler::Stage::Transform::Fn(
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

	use LibraryRest::Configuration;
}

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_span::SourceType;

use crate::Support::Upstream::Fn as Upstream;
