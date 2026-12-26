//! # Rewrite::Resource::Loader::Collector::ImplVisit: Visit for Struct

impl<'a, 'ast> Visit<'ast> for Struct<'a> {

	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		match self.Found {
			Some(_) => {},

			None => self.Match(Node),
		}

		walk_new_expression(self, Node);
	}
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

use super::Struct;
