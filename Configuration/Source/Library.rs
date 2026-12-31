//! # Rest: the JavaScript compiler on OXC
//!
//! ## Contract
//!
//! - Declares the crate's module tree and crate-level attributes: non-snake and
//!   non-camel case allowed, dead code allowed, `clippy::single_match` and
//!   sibling lints allowed.
//! - `MUST` expose every bounded context as a module path; no re-export
//!   (mechanism: no `pub use` in this file).
//! - `Template`, `Flag`, `Join`, `Read` and `Write` are `#[macro_use]` modules;
//!   `Classify` and `Inline` are declared inline because they have no
//!   `Classify.rs`/`Inline.rs` root.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the declared modules own all
//!   behaviour.
//! - Does not run a Node fallback or define the compiler pipeline; those live
//!   in the modules it declares.
//!
//! Schema index: `Library` declares the bounded contexts of the crate.
//!
//! Because: the path is the name, so a caller writes `Configuration::Parse::Fn`
//! instead of importing a facade.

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

#[macro_use]
pub mod Template;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

/// Rest's custom export dialect.
pub mod Export;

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

/// Opt-in upstream VS Code test staging (`LandTestMode`), compiled only with
/// the off-by-default `TestStage` Cargo feature.
#[cfg(feature = "TestStage")]
pub mod Test;

pub mod Apply;

pub mod Build;

pub mod Bundle;

pub mod CLI;

pub mod Compiler;

pub mod Declare;

pub mod Configuration;

pub mod Configure;

pub mod Coordinate;

pub mod Define;

pub mod Disable;

pub mod Exclude;

pub mod Bundler;

pub mod Fact;

pub mod Flavor;

pub mod Expose;

pub mod Identity;

pub mod Hoist;

pub mod Transpile;

/// The classification questions: extension, module format and source type.
/// Declared inline because there is no `Classify.rs` root beside the
/// `Classify/` directory.
pub mod Classify {
	pub mod Extension;

	pub mod ModuleFormat;

	pub mod SourceType;
}

pub mod Insert;

pub mod Layout;

pub mod Land;

pub mod Model;

pub mod Modules;

pub mod Mangle;

pub mod NLS;

pub mod Plan;

pub mod Policy;

pub mod Prerequisite;

/// Procedural Rest Container projection presets, generators and law tests.
pub mod Projection;

pub mod Replace;

pub mod Rewrite;

pub mod Sequential;

pub mod StaticBlock;

pub mod Receipt;

pub mod Realize;

pub mod Reducer;

pub mod Style;

/// The VS Code TypeScript schema parser and its procedural fixture generator.
pub mod Schema;

pub mod Strip;

pub mod Substitute;

/// The one inlining operation, declared inline because it owns a single child:
/// an `Inline.rs` beside it would be a facade with no content of its own. The
/// directory still exists on disk and `Inline::Runtime` resolves from it.
pub mod Inline {
	pub mod Runtime;
}

pub mod Worker;
