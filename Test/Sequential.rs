//! # Test::Sequential: a barrel becomes a loader, and only when unbundled
//!
//! ## Contract
//!
//! - Suite over `Sequential::Fn(<Text>, <Bundled>) -> Result<Outcome,
//!   Vec<String>>`: a barrel of two side-effect imports becomes the generated
//!   loader with its marker, the `await import` calls, the `main` re-export and
//!   the progress message; a bundled barrel and a module with no side-effect
//!   imports are `Unchanged`; a bound import is not a side effect; a parse
//!   error is `Err`.
//! - `MUST` rewrite only side-effect imports: a bound import stays untouched
//!   (mechanism: `Imports` collection).
//! - `MUST` return parse diagnostics as `Err` (mechanism: `Result<_,
//!   Vec<String>>`).
//!
//! ## Limits
//!
//! - Uses a two-import barrel and one bound-import fixture; other module shapes
//!   are not exercised.
//! - Does not test `Sequential::Selected`, `Witness` or a module matched by
//!   suffix.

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

#[path = "Sequential/Support.rs"]
pub mod Support;
#[path = "Sequential/BarrelBecomesALoader.rs"]
pub mod BarrelBecomesALoader;
#[path = "Sequential/BundledIsSkipped.rs"]
pub mod BundledIsSkipped;
#[path = "Sequential/NoSideEffectImportsIsUnchanged.rs"]
pub mod NoSideEffectImportsIsUnchanged;
#[path = "Sequential/BoundImportIsNotASideEffect.rs"]
pub mod BoundImportIsNotASideEffect;
#[path = "Sequential/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;
