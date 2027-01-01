//! # Bundle::Builder::Entry::Imports: every module specifier in one entry
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Path>) -> Vec<String>`: delegates to the shared
//!   `Syntactic::TypeScript::Rewrite::Import_Specifier::Fn` OXC AST walk, so
//!   the bundle entry and every other import-scanning consumer share one
//!   implementation.

/// Every module specifier in one entry, in source order.
pub(in crate::Bundle::Builder) fn Fn(Text: &str, Source: &Path) -> Vec<String> {

	Syntactic::TypeScript::Rewrite::Import_Specifier::Fn(Text, Source)
}

use std::path::Path;
