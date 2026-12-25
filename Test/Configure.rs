//! # Test::Configure: the option is selected by name, not by position
//!
//! ## Contract
//!
//! - Suite over `Configure::EditContext::Fn::Fn` on a synthetic
//!   `editorOptions.js` registration: flips `editContext` from `true` to
//!   `false`, prepends the marker, leaves a second run, another option name and
//!   an already-false default unchanged, and refuses a non-boolean default and
//!   a parse error.
//! - Suite over `Configure::Terminal::Default::Fn` on a synthetic schema: flips
//!   the `terminal.integrated.gpuAcceleration` default from `'auto'` to
//!   `'off'`, and leaves a second run, an unknown property and a missing
//!   default unchanged.
//! - `SelectedSchemaDispatchesToTerminal`: a `Subject::Schema` selection
//!   reaches `Terminal::Default` through `Configure::Selected::Fn`.
//! - `MUST NOT` overwrite a non-boolean default: `EditContext::Fn` returns an
//!   error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses synthetic registration and schema text, not real upstream files.
//! - Does not test other option names or other schema properties beyond the
//!   fixtures it replaces in place.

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

#[path = "Configure/Support.rs"]
pub mod Support;
#[path = "Configure/EditContext.rs"]
pub mod EditContext;
#[path = "Configure/Selected.rs"]
pub mod Selected;
#[path = "Configure/Terminal.rs"]
pub mod Terminal;
