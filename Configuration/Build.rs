//! # LibraryRest::Build: bake the crate version and compile runtime sources
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads `Cargo.toml`
//!   through `Compositional::Environment::Manifest::Package_Boilerplate::Fn`,
//!   emits `CARGO_PKG_VERSION` from the manifest's version, watches
//!   `../../Target/Knowledge.redb` when the store exists (an absent store is
//!   never watched: Cargo treats a watched missing path as stale on every
//!   build), compiles the runtime and rewrite-program TypeScript, and emits
//!   the directives.
//! - `Compile::Fn(&mut Build, &Path, &Path, Option<&str>) -> Result<(), Box<dyn
//!   Error>>`: compiles one TypeScript file to `Out` with the OXC pipeline
//!   (parse, transform, codegen), and watches the source. The extension map and
//!   parse are the shared `Syntactic::TypeScript::SourceType::Fn::Fn` /
//!   `Syntactic::TypeScript::Parse::Fn::Fn` boundary (`.cts` stays TypeScript
//!   CommonJS so a fragment keeps top-level `return`).
//! - `Runtime::Fn(&mut Build) -> Result<(), Box<dyn Error>>`: compiles the four
//!   runtime sources into `OUT_DIR/Inline/Runtime`.
//! - `Scripts::Fn(&mut Build) -> Result<(), Box<dyn Error>>`: compiles every
//!   `.ts`/`.cts` under `Configuration/Source` (except `Inline/`, compiled by
//!   `Runtime`, and `Rewrite/Polyfill/`, bundled by `Server::Polyfill`) into
//!   `OUT_DIR/<relative>.js`.
//! - Shell polyfill bundles are not compiled here: `Server::Polyfill` bundles
//!   `Configuration/Source/Rewrite/Polyfill/*.ts` into the tree's
//!   `rewrite/Polyfill/` at tree-build time, so `cargo build -p Rest` does not
//!   depend on `Wind/Target`.
//! - `MUST` write runtime output under `OUT_DIR/Inline/Runtime` so the
//!   `include_str!` paths in `Inline::Runtime` resolve.
//! - Refuses an unreadable manifest, a parse/transform/codegen failure, or an
//!   I/O failure (mechanism: `Result` returned from `main`).
//!
//! ## Limits
//!
//! - The manifest read and version extraction are delegated to
//!   `Compositional::Environment::Manifest::Package_Boilerplate::Fn`; this file
//!   adds no manifest parsing of its own.
//! - It compiles only the runtime and rewrite programs; `extensions/*/src` is
//!   not built here.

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

#[path = "Build/Compile.rs"]
mod Compile;

#[path = "Build/Runtime.rs"]
mod Runtime;

#[path = "Build/Scripts.rs"]
mod Scripts;

#[path = "Build/Walk.rs"]
mod Walk;

#[path = "Build/Emit_Gallery_Program.rs"]
mod Emit_Gallery_Program;

/// The pure gallery-program renderer shared with the library tests; the
/// build script compiles it with the same `serde_json` dependency.
#[path = "Source/Rewrite/Shapes/Product/Gallery_Program.rs"]
mod Gallery_Program;

/// Bake the crate version and compile the runtime and rewrite-program
/// TypeScript into `OUT_DIR`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Compositional::Environment::Manifest::Package_Boilerplate::Fn(
		&mut Directives,
	)?;

	Identity::Emit::Fn(&mut Directives, &std::env::current_dir()?)?;

	// A `Fact::*!` expansion reads the store at compile time; without this
	// trigger a re-derived fact would leave a stale expansion cached.
	Directives.Watch_Existing("../../Target/Knowledge.redb");

	Runtime::Fn(&mut Directives)?;

	Scripts::Fn(&mut Directives)?;

	Emit_Gallery_Program::Fn(&mut Directives)?;

	Directives.Emit()?;

	Ok(())
}

use Compositional::Build::Build::Struct as Build;
