//! # Patch: validated range edits on one source revision (shared re-export)
//!
//! ## Contract
//!
//! - This module is Rest's historical name for the shared
//!   `Syntactic::Text::Patch` engine; `Edit`, `Fn` and `Refusal` are
//!   re-exported unchanged so every existing call site keeps one
//!   implementation.
//! - New code should use `Syntactic::Text::Patch` directly, or
//!   `Syntactic::TypeScript::Rewrite` for AST-located edits.
//!
//! ## Limits
//!
//! - Does not write to disk; the call is all-or-nothing and returns text only.
//! - Pure text; no parser, file I/O or span conversion. Use
//!   `Syntactic::TypeScript::Rewrite` for AST-located edits.

pub use Syntactic::Text::Patch::{Edit, Fn, Refusal};
