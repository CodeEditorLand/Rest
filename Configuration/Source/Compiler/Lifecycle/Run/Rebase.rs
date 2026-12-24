//! # Compiler::Lifecycle::Run::Rebase: rewrite relative import specifiers for a relocated output root
//!
//! ## Contract
//!
//! - `Fn::Fn(Text:&str, File:&str, Root:&str, Destination:&Path) -> String`:
//!   rewrites each relative import/export specifier that resolves outside the
//!   compiled input root so it resolves from `Destination` instead, while
//!   leaving specifiers inside the root unchanged because the output tree
//!   mirrors the input tree.
//! - `MUST` read specifiers from the OXC AST, never from a text regex.
//! - `MUST` leave unparseable text untouched so the compiler reports the
//!   parse error.
//!
//! ## Modules
//!
//! - `Fn`: the entry point that collects and applies the specifier edits.
//! - `Rebased`: the output-relative specifier when a specifier escapes `Root`.
//! - `Normalised`: normalise a path to forward-slash segments.
//! - `Resolved`: resolve a relative specifier against a directory.
//! - `Relative`: the relative specifier from one path to another.
//!
//! ## Limits
//!
//! - Bare specifiers (`pkg`, `node:fs`) and absolute specifiers are never
//!   rewritten.
//! - Rewriting is textual replacement of the specifier literal inside the
//!   original text, so formatting and comments stay exactly as authored.

pub mod Fn;

pub mod Rebased;

pub mod Normalised;

pub mod Resolved;

pub mod Relative;
