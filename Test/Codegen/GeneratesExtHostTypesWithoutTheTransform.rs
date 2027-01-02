//! # Test::Codegen::GeneratesExtHostTypesWithoutTheTransform: `extHostTypes.ts` parses and generates through OXC alone

/// `extHostTypes.ts` parses and generates through OXC alone.
#[test]
pub fn Fn() {
	let Path = Upstream().join("vs/workbench/api/common/extHostTypes.ts");

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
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

	let Generated = Codegen::new().build(&Parsed.program);

	assert!(
		Generated.code.len() > 1_000,
		"the module generates: {} bytes",
		Generated.code.len()
	);
}

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_span::SourceType;

use crate::Support::Upstream::Fn as Upstream;
