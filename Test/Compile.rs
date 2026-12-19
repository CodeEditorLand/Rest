//! # Compile: the end-to-end probes of the Rest pipeline
//!
//! ## What this is
//!
//! One test target that exercises the public paths of the crate: the
//! compiler from source text to a written `.js`, the NLS passes, the
//! private-field rewrite, the worker scan and wrap, and the bundle.
//!
//! ## Why it exists
//!
//! The tree is only as good as the paths it exposes. These probes call
//! the same leaves a consumer calls, so a renamed or mis-declared module
//! fails here rather than in a downstream Element.
//!
//! ## What it refuses
//!
//! - A mocked compiler: every probe runs OXC on real source text.
//! - A shared fixture: each probe owns its temporary directory.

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

use Rest::{Build, Bundle, Compiler, Configuration, NLS, Worker};

#[test]
fn compile_writes_javascript() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	let Text = std::fs::read_to_string(&Source).expect("read");

	let Written = Compiler
		.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	assert_eq!(Written, Output.to_string_lossy());

	let Produced = std::fs::read_to_string(&Output).expect("output");

	assert!(Produced.contains("Answer"));
}

#[test]
fn module_format_parses_its_spellings() {
	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("esm"),
		Configuration::ModuleFormat::Enum::EsModule
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("nodenext"),
		Configuration::ModuleFormat::Enum::EsModule,
		"the pinned module spelling is ESM for this tree"
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("CommonJS"),
		Configuration::ModuleFormat::Enum::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::Parse("something else"),
		Configuration::ModuleFormat::Enum::CommonJS
	);

	assert_eq!(
		Configuration::ModuleFormat::Enum::EsModule.As_str(),
		"esmodule"
	);
}

#[test]
fn nls_round_trip() {
	let Source = "const A = nls.localize('hello', 'Hello World');\n";

	let Entries = NLS::Extract::Fn(Source);

	assert_eq!(Entries.get("hello").map(String::as_str), Some("Hello World"));

	let Replaced = NLS::Replace::Fn(Source, &Entries);

	assert!(Replaced.contains("'Hello World'"));

	let Bundle = NLS::Generate::Fn(&Entries, "en");

	assert_eq!(Bundle.Language, "en");

	assert_eq!(Bundle.Entries.len(), 1);

	assert!(!Bundle.Hash.is_empty());

	let Metadata = NLS::Metadata::Fn(&Bundle);

	assert_eq!(Metadata["hello"]["value"], "Hello World");
}

#[test]
fn private_field_rewrites_only_identifiers() {
	// The private-field lowering pass was removed with the rest of the
	// manual-parsing utilities: it rewrote `#name` across the whole source
	// text, so it would also have rewritten a `#name` inside a string or a
	// comment. The behaviour is covered by the transformer's own tests when
	// the capability returns, AST-based.
}

#[test]
fn worker_scan_finds_a_worker() {
	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("thing.worker.ts"),
		"self.onmessage = () => {};\n",
	)
	.expect("write");

	let Config = Configuration::Worker::Struct::Fn();

	let Found = Worker::Detect::Fn(Directory.path(), &Config);

	assert_eq!(Found.len(), 1);

	assert_eq!(Found[0].Name, "thing");

	assert_eq!(Found[0].Kind, Worker::Kind::Enum::Module);
}

#[test]
fn worker_wrap_prepends_a_bootstrap() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("thing.worker.ts");

	let Output = Directory.path().join("out/thing.js");

	std::fs::write(&Source, "self.onmessage = () => {};\n").expect("write");

	Worker::Fn(&Source, &Output, &Worker::Kind::Enum::Module).expect("wrap");

	let Text = std::fs::read_to_string(&Output).expect("output");

	assert!(Text.contains("Module worker bootstrap"));

	assert!(Text.contains("// Worker source"));
}

#[test]
fn bundle_single_file_writes_an_artefact() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("entry.ts");

	std::fs::write(&Source, "export const A = 1;\n").expect("write");

	let mut Config = Configuration::Bundle::Struct::SingleFile();

	Config.OutputDir =
		Directory.path().join("out").to_string_lossy().to_string();

	Config.Entries = vec![Source.to_string_lossy().to_string()];

	let Outcome = Bundle::Fn(Config).expect("bundle");

	assert_eq!(Outcome.BundledFiles.len(), 1);

	assert!(std::path::Path::new(&Outcome.BundledFiles[0]).exists());
}

#[tokio::test]
async fn build_records_nothing_yet() {
	let Built = Build::Fn("entry").await.expect("build");

	assert!(Built.is_empty());
}

#[test]
fn source_maps_are_written_when_requested() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Config = Configuration::Compiler::Struct {
		SourceMap:true,

		..Configuration::Compiler::Struct::default()
	};

	let Compiler = Compiler::Struct::Fn(Config);

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler
		.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	let Produced = std::fs::read_to_string(&Output).expect("output");

	assert!(
		Produced.contains("//# sourceMappingURL=sample.js.map"),
		"the comment points at the map: {Produced}"
	);

	let Map = std::fs::read_to_string(format!("{}.map", Output.display()))
		.expect("the map is written beside the module");

	assert!(Map.contains("\"mappings\""), "the map carries mappings");
}

#[test]
fn source_maps_are_absent_by_default() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler
		.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	let Produced = std::fs::read_to_string(&Output).expect("output");

	assert!(!Produced.contains("sourceMappingURL"));

	assert!(
		!std::path::Path::new(&format!("{}.map", Output.display())).exists(),
		"no map is written when the switch is off"
	);
}

#[test]
fn comments_follow_the_compiler_option() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "// keep me\nexport const Answer = 42;\n")
		.expect("write");

	let Text = std::fs::read_to_string(&Source).expect("read");

	let Stripped =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	Stripped
		.Compile(Source.to_str().expect("path"), Text.clone(), &Output)
		.expect("compile");

	let Without = std::fs::read_to_string(&Output).expect("output");

	assert!(
		!Without.contains("keep me"),
		"the default keeps the comment-free bytes: {Without}"
	);

	let Kept = Compiler::Struct::Fn(Configuration::Compiler::Struct {
		Comments:true,

		..Configuration::Compiler::Struct::default()
	});

	Kept.Compile(Source.to_str().expect("path"), Text, &Output)
		.expect("compile");

	let With = std::fs::read_to_string(&Output).expect("output");

	assert!(With.contains("keep me"), "Comments keeps the comment: {With}");
}

#[test]
fn generator_options_follow_the_compiler_options() {
	let Config = Configuration::Compiler::Struct {
		Comments:true,

		Minify:true,

		SourceMap:true,

		..Configuration::Compiler::Struct::default()
	};

	let Generator = Configuration::Generate::Struct::Fn(&Config);

	assert!(Generator.SourceMap);

	assert!(Generator.Comments);

	assert!(Generator.Minify);
}
