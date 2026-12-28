//! # Rewrite::Resource::Loader::Replacement

/// The base URL the current placement produces.
pub fn Fn() -> String { ReplacementFor(&Witness()) }

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression, NewExpression},
		GetSpan,
	},
	Traverse::{Visit, walk::walk_new_expression},
};

use crate::{
	Rewrite::{
		Contract::{
			Outcome::Enum as Outcome,
			Placement::Struct as Placement,
			Witness::Fn as Witness,
		},
		Resource::Loader::ReplacementFor::Fn as ReplacementFor,
	},
};

use Syntactic::Text::Patch as Patch;
