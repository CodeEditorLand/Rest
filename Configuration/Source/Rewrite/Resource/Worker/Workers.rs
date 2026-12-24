//! # Rewrite::Resource::Worker::Workers

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;


/// Collects every `new URL("<worker entry>", import.meta.url)` construction.
pub(crate) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) File:&'a str,

	pub(super) Found:Vec<(usize, usize, String)>,
}

pub mod ImplVisit;
pub mod Match;
