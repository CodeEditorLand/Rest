//! # Rewrite::Resource::Loader::ReplacementFor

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


/// The loader base URL, for one placement.
pub fn Fn(Placement:&Placement) -> String {
	crate::Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For::Fn(Placement.Application)
}
