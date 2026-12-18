//! # Rest: the JavaScript compiler on OXC
//!
//! ## What this is
//!
//! `Rest` compiles VS Code's TypeScript and JavaScript source into the
//! modules Cocoon loads at run time. Parsing, transformation and code
//! generation are native OXC calls; no Node process sits in the pipeline.
//!
//! ## Why it exists
//!
//! The Element chain hands Rest a selected compilation root and a set of
//! typed options, and Rest answers with compiled JavaScript plus the
//! observations it made on the way. Keeping the pipeline in Rust means one
//! process per build and one parse per file.
//!
//! ## What it refuses
//!
//! - A Node fallback: the default compiler is OXC. `Bundle::Esbuild` is an
//!   explicit, separately selected escape hatch, never the path.
//! - A second parse per file: `Compiler::Struct::Compile` parses once and
//!   borrows the AST through transform and codegen.
//! - A re-export: the path is the name, so a caller writes
//!   `Configuration::Parse::Fn` instead of importing a facade.
//!
//! Schema index: `Library` declares the bounded contexts of the crate.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	// House style: a decision is a `match` with named arms, never an
	// `if let`, `matches!` or `?` shortcut. These lints contradict that
	// rule, so they are off crate-wide rather than per site.
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

#[macro_use]
pub mod Template;

pub mod Assembly;

#[macro_use]
pub mod Flag;

#[macro_use]
pub mod Join;

#[macro_use]
pub mod Read;

#[macro_use]
pub mod Write;

pub mod Artifact;

pub mod Extension;

pub mod Reach;

pub mod Server;

pub mod Apply;

pub mod Build;

pub mod Bundle;

pub mod CLI;

pub mod Compiler;

pub mod Configuration;

pub mod Configure;

pub mod Coordinate;

pub mod Define;

pub mod Disable;

pub mod Exclude;

pub mod Facts;

pub mod Flavor;

pub mod Expose;

pub mod Identity;

pub mod Hoist;

/// The crate's one classification question. Declared inline because it owns a
/// single child, so a `Classify.rs` beside it would be a facade with no content
/// of its own; the directory still exists on disk and `Classify::SourceType`
/// resolves from it.
pub mod Classify {
	pub mod Extension;

	pub mod ModuleFormat;

	pub mod SourceType;
}

pub mod Inject;

pub mod Insert;

pub mod Layout;

pub mod Land;

pub mod Model;

pub mod Modules;

pub mod NLS;

pub mod Patch;

pub mod Plan;

pub mod Policy;

pub mod Prerequisite;

pub mod Replace;

pub mod Rewrite;

pub mod Sequential;

pub mod StaticBlock;

pub mod Receipt;

pub mod Realize;

pub mod Style;

pub mod Strip;

pub mod Substitute;

/// The one inlining operation, declared inline because it owns a single child:
/// a `Inline.rs` beside it would be a facade with no content of its own. The
/// directory still exists on disk and `Inline::Runtime` resolves from it.
pub mod Inline {
	pub mod Runtime;
}

pub mod Worker;

// What Rest announces to the store, and how it asks. It needs nothing: the
// pinned upstream source is an input, not an artefact some other Element
// publishes.
StoreNotice::Notice! {
	Element: "Rest",
	Needs: [],
}
