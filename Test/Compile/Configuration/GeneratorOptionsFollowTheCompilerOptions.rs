use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `Configuration::Stage::Generate::Struct::Fn` copies `Comments`, `Minify` and
/// `SourceMap` from the compiler config.
#[test]
pub fn Fn() {
	let Config = Configuration::Request::Compiler::Struct {
		Comments:true,

		Minify:true,

		SourceMap:true,

		..Configuration::Request::Compiler::Struct::default()
	};

	let Generator = Configuration::Stage::Generate::Struct::Fn(&Config);

	assert!(Generator.SourceMap);

	assert!(Generator.Comments);

	assert!(Generator.Minify);
}
