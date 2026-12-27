//! # Rewrite::Resource::Loader::Replacement

/// The base URL the current placement produces.
pub fn Fn() -> String { ReplacementFor(&Witness()) }

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression, NewExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_new_expression};
use Syntactic::TypeScript::Oxc::GetSpan;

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
