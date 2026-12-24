//! # Test::Compile: the end-to-end probes of the Rest pipeline
//!
//! ## Contract
//!
//! - Probes the public leaves: `Compiler::Struct::Compile` writes JavaScript
//!   (with source maps and comments following the options), `ModuleFormat`
//!   parses its spellings, the NLS passes round-trip (including `localize2`'s
//!   `{ value, original }` shape, object-key extraction, `Messages` and
//!   `Tree`), `Mangle::Fn::Fn` renames a `#private` member, `Worker::Detect` finds
//!   a worker and `Worker::Fn` wraps it, `Bundle::Fn` writes an artifact, the
//!   bundle configuration defaults and `Bundle::Rolldown` platform/split-chunk
//!   mapping hold, and `Build::Fn` compiles one entry into its output
//!   directory.
//! - `MUST` run OXC on real source text, not a mocked compiler (mechanism: each
//!   probe writes a real file and compiles it).
//! - `MUST NOT` share a fixture: each probe owns its temporary directory
//!   (mechanism: `tempfile::tempdir`).
//!
//! ## Limits
//!
//! - `mangle_renames_private_members_across_the_module` covers the AST-based
//!   `#private` rename and leaves a same-spelled string literal alone.
//! - `build_compiles_one_entry` covers the one-file walk build; the directory
//!   walk and its suffix matching are not exercised here.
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

#[path = "Compile/Compiler.rs"]
pub mod Compiler;
#[path = "Compile/Configuration.rs"]
pub mod Configuration;
#[path = "Compile/NLS.rs"]
pub mod NLS;
#[path = "Compile/Mangle.rs"]
pub mod Mangle;
#[path = "Compile/Worker.rs"]
pub mod Worker;
#[path = "Compile/Bundle.rs"]
pub mod Bundle;
#[path = "Compile/Build.rs"]
pub mod Build;
