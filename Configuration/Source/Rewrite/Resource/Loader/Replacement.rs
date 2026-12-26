//! # Rewrite::Resource::Loader::Replacement

/// The base URL the current placement produces.
pub fn Fn() -> String { ReplacementFor(&Witness()) }

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, Expression, NewExpression};

use oxc_ast_visit::{Visit, walk::walk_new_expression};

use oxc_span::GetSpan;

use crate::{
	Patch,
	Rewrite::{
		Contract::{
			Outcome::Enum as Outcome,
			Placement::Struct as Placement,
			Witness::Fn as Witness,
		},
		Resource::Loader::ReplacementFor::Fn as ReplacementFor,
	},
};
