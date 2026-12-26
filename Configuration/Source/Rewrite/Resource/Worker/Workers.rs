//! # Rewrite::Resource::Worker::Workers

/// Collects every `new URL("<worker entry>", import.meta.url)` construction.
pub(crate) struct Struct<'a> {

	pub(super) Text:&'a str,

	pub(super) File:&'a str,

	pub(super) Found:Vec<(usize, usize, String)>,
}

pub mod ImplVisit;

pub mod Match;

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, Expression, NewExpression};

use oxc_ast_visit::{Visit, walk::walk_new_expression};

use oxc_span::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};
