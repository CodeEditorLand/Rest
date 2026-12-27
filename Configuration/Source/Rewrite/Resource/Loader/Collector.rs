//! # Rewrite::Resource::Loader::Collector

/// Collects the span of the first matching `new URL` argument.
pub(crate) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) Found:Option<(usize, usize)>,
}

pub mod ImplVisit;

pub mod Match;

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
