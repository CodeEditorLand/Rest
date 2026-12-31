//! # Test::Helper: the decorator helpers are inlined, not imported
//!
//! ## Contract
//!
//! - Suite over `Compiler::Struct::Compile` of the real fixture
//!   `Test/Helper/Service.ts`: the emitted JavaScript is deterministic,
//!   contains no `oxc-project` import, leaves no `as default` export, defines
//!   `_decorate` and `_decorateParam` with their parameter lists, and calls
//!   `_decorate([`.
//! - `MUST NOT` check presence by name alone: the assertions match full
//!   signatures so `_decoratee` cannot pass as `_decorate` (mechanism:
//!   `Code.contains` with parameter text).
//! - `MUST NOT` use a fixture that exists only as a string: the source is a
//!   `.ts` file and the emitted `.js` is written under
//!   `CARGO_TARGET_TMPDIR/Helper/Service.js` so it can be read afterwards.
//!
//! ## Limits
//!
//! - Covers only the `Service.ts` fixture and the two decorator helpers it
//!   uses; other OXC helpers are not exercised.
//! - The invariants are the expectation: helper inlining, definition signatures
//!   and determinism; exact emitted bytes are owned by the compiler formatting
//!   rules, not pinned to a golden file.
//!
//! Because: OXC emits imports of `@oxc-project/runtime/helpers/...`, which
//! exists in no `node_modules` here, so Rest inlines each helper definition.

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

#[path = "Helper/Support.rs"]
pub mod Support;
#[path = "Helper/InlinesRequireFormOfRuntimeHelpers.rs"]
pub mod InlinesRequireFormOfRuntimeHelpers;
#[path = "Helper/InlinesTheDecoratorHelpers.rs"]
pub mod InlinesTheDecoratorHelpers;
