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

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression, NewExpression},
		GetSpan,
	},
	Traverse::{Visit, walk::walk_new_expression},
};

use crate::{
	Rewrite::Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
};

use super::Struct;

use Syntactic::Text::Patch as Patch;
