//! # Rewrite::Resource::Worker::Workers

/// Collects every `new URL("<worker entry>", import.meta.url)` construction.
pub(crate) struct Struct<'a> {
	pub(super) Text:&'a str,

	pub(super) File:&'a str,

	pub(super) Found:Vec<(usize, usize, String)>,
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
	Patch,
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};
