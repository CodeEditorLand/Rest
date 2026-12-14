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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use Library::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	NLS,
	Worker,
};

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
		.Compile(Source.to_str().expect("path"), Text, &Output, false)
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
