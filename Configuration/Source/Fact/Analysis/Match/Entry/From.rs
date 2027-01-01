//! # Fact::Analysis::Match::Entry::From: run every declared kind with an empty enum table
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, &[Store::Knowledge::FactKind::Type]) ->
//!   Vec<Hit::MatchHit>`: runs every declared kind over one parsed program with
//!   an empty enum table.
//!
//! ## Limits
//!
//! - Delegates to `From_With` with an empty table.

/// Run every declared kind over one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Kinds: &[Store::Knowledge::FactKind::Type],
) -> Vec<super::super::Hit::MatchHit> {
	From_With::Fn(Text, Program, Kinds, &bbtree::unsync::BBTreeMap::new())
}

use super::From_With;
