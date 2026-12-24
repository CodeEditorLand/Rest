//! # Rewrite::Resource::Loader::Collector

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;


/// Collects the span of the first matching `new URL` argument.
pub(crate) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) Found:Option<(usize, usize)>,
}

pub mod ImplVisit;
pub mod Match;
