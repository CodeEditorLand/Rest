//! # Test::Compile: the end-to-end probes of the Rest pipeline
//!
//! ## Contract
//!
//! - Probes the public leaves: `Compiler::Struct::Compile` writes JavaScript
//!   (with source maps and comments following the options), `ModuleFormat`
//!   parses its spellings, the NLS passes round-trip, `Worker::Detect` finds a
//!   worker and `Worker::Fn` wraps it, `Bundle::Fn` writes an artifact, and
//!   `Build::Fn` returns empty.
//! - `MUST` run OXC on real source text, not a mocked compiler (mechanism: each
//!   probe writes a real file and compiles it).
//! - `MUST NOT` share a fixture: each probe owns its temporary directory
//!   (mechanism: `tempfile::tempdir`).
//!
//! ## Limits
//!
//! - `private_field_rewrites_only_identifiers` is an empty placeholder: the
//!   private-field lowering pass was removed, so the test asserts nothing.
//! - `build_records_nothing_yet` records the current empty `Build::Fn` result,
//!   not a finished build.
//! - Does not cover every public path; other suites own the focused units.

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

use LibraryRest::{Build, Bundle, Compiler, Configuration, NLS, Worker};

/// `Compiler::Struct::Compile` writes a `.js` file containing the module's
/// export.
#[test]
fn compile_writes_javascript() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler =
		Compiler::Struct::Fn(Configuration::Compiler::Struct::default());

	let Text = std::fs::read_to_string(&Source).expect("read");

	assert_eq!(
		Compiler
			.Compile(Source.to_str().expect("path"), Text, &Output)
			.expect("compile"),
		Output.to_string_lossy()
	);

	assert!(
		std::fs::read_to_string(&Output).expect("output").contains("Answer")
	);
}

/// `ModuleFormat::Enum::Parse` maps the pinned spellings and `As_str` renders
/// `EsModule` as `"esmodule"`.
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

/// NLS extraction, replacement, bundle generation and metadata round-trip one
/// localized string.
#[test]
fn nls_round_trip() {
	let Source = "const A = nls.localize('hello', 'Hello World');\n";

	let Entries = NLS::Extract::Fn(Source);

	assert_eq!(Entries.get("hello").map(String::as_str), Some("Hello World"));

	assert!(NLS::Replace::Fn(Source, &Entries).contains("'Hello World'"));

	let Bundle = NLS::Generate::Fn(&Entries, "en");

	assert_eq!(Bundle.Language, "en");

	assert_eq!(Bundle.Entries.len(), 1);

	assert!(!Bundle.Hash.is_empty());

	assert_eq!(NLS::Metadata::Fn(&Bundle)["hello"]["value"], "Hello World");
}

/// NLS extraction ignores calls whose key or value is not a string literal,
/// unrelated receivers, and keeps the first default for duplicate keys.
#[test]
fn nls_extract_refuses_non_string_literals() {
	let Entries = NLS::Extract::Fn(
		r#"
const A = localize('key.a', 'Default A');
const B = localize(KEY_CONSTANT, 'Ignored key');
const C = localize('key.c', someValue);
const D = localize('key.d', `template`);
const E = localize('key.e', 42);
const F = other.localize('key.f', 'Ignored receiver');
const G = nls.localize('key.a', 'Second default');
const H = nls.localize2('key.h', 'Default H');
"#,
	);

	assert_eq!(Entries.len(), 2);

	assert_eq!(Entries.get("key.a").map(String::as_str), Some("Default A"));

	assert_eq!(Entries.get("key.h").map(String::as_str), Some("Default H"));

	assert!(!Entries.contains_key("key.c"));

	assert!(!Entries.contains_key("key.d"));

	assert!(!Entries.contains_key("key.e"));

	assert!(!Entries.contains_key("key.f"));
}

/// Asserts nothing: the private-field lowering pass was removed, and this
/// placeholder records why.
#[test]
fn private_field_rewrites_only_identifiers() {
	// The private-field lowering pass was removed with the rest of the
	// manual-parsing utilities: it rewrote `#name` across the whole source
	// text, so it would also have rewritten a `#name` inside a string or a
	// comment. The behaviour is covered by the transformer's own tests when
	// the capability returns, AST-based.
}

/// `Worker::Detect::Fn` finds a `*.worker.ts` file and derives its name and
/// default kind.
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

/// `Worker::Fn` prepends the module bootstrap and the worker-source marker.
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

	let Expected = Source.to_string_lossy().replace('\\', "/");

	assert!(
		Text.contains(Expected.as_str()),
		"the bootstrap imports the source with `/` separators: {Text}"
	);
}

/// `Bundle::Fn` in single-file mode writes one bundled file.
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

/// `Build::Fn` currently returns an empty result.
#[tokio::test]
async fn build_records_nothing_yet() {
	assert!(Build::Fn("entry").await.expect("build").is_empty());
}

/// `Compiler::Struct` with `SourceMap` true writes the map beside the module
/// and appends the `sourceMappingURL` comment.
#[test]
fn source_maps_are_written_when_requested() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "export const Answer = 42;\n").expect("write");

	let Compiler = Compiler::Struct::Fn(Configuration::Compiler::Struct {
		SourceMap:true,

		..Configuration::Compiler::Struct::default()
	});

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

	let Parsed:serde_json::Value =
		serde_json::from_str(&Map).expect("the map is JSON");

	let SourcePath = Parsed["sources"][0].as_str().unwrap_or("");

	assert!(
		SourcePath.ends_with("out/sample.js.map")
			&& !SourcePath.contains('\\'),
		"the map's source path uses `/` separators: {SourcePath}"
	);
}

/// With `SourceMap` default false, no map is written and no
/// `sourceMappingURL` comment appears.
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

	assert!(
		!std::fs::read_to_string(&Output)
			.expect("output")
			.contains("sourceMappingURL")
	);

	assert!(
		!std::path::Path::new(&format!("{}.map", Output.display())).exists(),
		"no map is written when the switch is off"
	);
}

/// The default compiler strips comments and `Comments: true` keeps them.
#[test]
fn comments_follow_the_compiler_option() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("sample.ts");

	let Output = Directory.path().join("out/sample.js");

	std::fs::write(&Source, "// keep me\nexport const Answer = 42;\n")
		.expect("write");

	let Text = std::fs::read_to_string(&Source).expect("read");

	Compiler::Struct::Fn(Configuration::Compiler::Struct::default())
		.Compile(Source.to_str().expect("path"), Text.clone(), &Output)
		.expect("compile");

	let Without = std::fs::read_to_string(&Output).expect("output");

	assert!(
		!Without.contains("keep me"),
		"the default keeps the comment-free bytes: {Without}"
	);

	Compiler::Struct::Fn(Configuration::Compiler::Struct {
		Comments:true,

		..Configuration::Compiler::Struct::default()
	})
	.Compile(Source.to_str().expect("path"), Text, &Output)
	.expect("compile");

	let With = std::fs::read_to_string(&Output).expect("output");

	assert!(With.contains("keep me"), "Comments keeps the comment: {With}");
}

/// `Configuration::Generate::Struct::Fn` copies `Comments`, `Minify` and
/// `SourceMap` from the compiler config.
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
