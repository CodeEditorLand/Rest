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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression, NewExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_new_expression};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{
		Outcome::Enum as Outcome,
		Placement::Struct as Placement,
		Witness::Fn as Witness,
	},
};
use super::Struct;
