//! # Test::Compile::Configuration::GeneratorOptionsFollowTheCompilerOptions: `Configuration::Stage::Generate::Struct::Fn` copies `Comments`, `Minify` and `SourceMap` from the compiler config

/// `Configuration::Stage::Generate::Struct::Fn` copies `Comments`, `Minify` and
/// `SourceMap` from the compiler config.
#[test]
pub fn Fn() {
	let Config = Configuration::Request::Compiler::RequestCompilerRow {
		Comments: true,

		Minify: true,

		SourceMap: true,

		..Configuration::Request::Compiler::RequestCompilerRow::default()
	};

	let Generator =
		Configuration::Stage::Generate::StageGenerateRowType::Fn(&Config);

	assert!(Generator.SourceMap);

	assert!(Generator.Comments);

	assert!(Generator.Minify);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
