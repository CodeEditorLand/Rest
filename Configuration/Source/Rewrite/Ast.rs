//! # Rewrite::Ast: Rest-local AST helpers for the rewrite passes
//!
//! ## Contract
//!
//! - `Method_Span::Fn`: the byte span of the first class method with a given
//!   name, computed from the OXC AST.
//! - `Placeholder::Fn`: substitute `__LAND_*__` placeholder tokens in the AST
//!   nodes (identifiers, string/template/regex literals and comments) that
//!   carry them, preserving every other byte of the template.
//! - Both helpers parse through `Syntactic::TypeScript::Parse` (the shared OXC
//!   parse boundary) and apply edits through `Patch` (validated span edits).
//!
//! ## Limits
//!
//! - Template fragments may carry a top-level `return` (the `.cts` rewrite
//!   programs), so the helpers parse with the CommonJS TypeScript source type
//!   first and retry with the module TypeScript source type only when that
//!   parse fails (for example top-level `await` or `import.meta`). A fragment
//!   that fails both parses keeps its placeholders unchanged.
//! - Placeholder substitution is a template renderer, not a rewriter of user
//!   source: callers supply the replacement text and remain responsible for it
//!   being a valid expression/statement in the template's position.

pub mod Method_Span;

pub mod Placeholder;
