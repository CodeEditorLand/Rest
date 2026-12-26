//! # Rewrite::Resource::Loader::ReplacementFor

/// The loader base URL, for one placement.
pub fn Fn(Placement:&Placement) -> String {

	crate::Rewrite::Shapes::Program::Substitute::Loader_Base_URL_For::Fn(
		Placement.Application,
	)
}

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, Expression, NewExpression};

use oxc_ast_visit::{Visit, walk::walk_new_expression};

use oxc_span::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
};
