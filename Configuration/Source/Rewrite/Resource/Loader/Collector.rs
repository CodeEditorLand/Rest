//! # Rewrite::Resource::Loader::Collector

/// Collects the span of the first matching `new URL` argument.
pub(crate) struct Struct<'a> {

	pub(super) Text:&'a str,

	pub(super) Found:Option<(usize, usize)>,
}

pub mod ImplVisit;

pub mod Match;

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

use Syntactic::Text::Patch as Patch;
