//! # Test::Strip: the import is a node, the edit is its bytes
//!
//! ## Contract
//!
//! - Suite over `Strip::CSS::Fn(<Text>, <FilePath>) -> Result<Option<String>,
//!   Vec<String>>`: every side-effect `.css` import becomes the loader call, a
//!   JavaScript import, a bound CSS import and a `.css` string in a call are
//!   left `None`, and a parse error is `Err`.
//! - Suite over `Strip::SourceMap::Fn(<Text>, <MapExists>) -> Option<String>`:
//!   a dangling source-map comment is removed, a comment whose map exists is
//!   kept, a module without a comment is `None`, and a comment-only module
//!   becomes one newline.
//! - Suite over `Strip::CSSInline::Fn(<Text>, <FilePath>, <Read>)`: a found
//!   stylesheet is embedded as a `style` element with its quotes escaped, a
//!   relative `url(...)` in it is rebased to the application root, a missing
//!   stylesheet falls back to the loader call, and no CSS import is `None`.
//! - `MUST NOT` rewrite an import with bindings or a `.css` string outside an
//!   import (mechanism: the import declaration's `specifiers` match).
//!
//! ## Limits
//!
//! - Uses synthetic module text; no real stylesheet or module is read.
//! - Does not test a `.css` import inside a block, nor the `//@` source-map
//!   spelling.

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

#[path = "Strip/Support.rs"]
pub mod Support;
#[path = "Strip/CSS.rs"]
pub mod CSS;
#[path = "Strip/CSSInline.rs"]
pub mod CSSInline;
#[path = "Strip/SourceMap.rs"]
pub mod SourceMap;
