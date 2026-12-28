//! # Rewrite::Resource::Loader::Marker

/// The marker the rewritten module carries.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Loader;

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
