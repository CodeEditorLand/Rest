//! # Rewrite::Resource::Worker::Marker

/// The marker the worker-URL rewrite leaves behind.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Worker;

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression, NewExpression},
		GetSpan,
	},
	Traverse::{Visit, walk::walk_new_expression},
};

use crate::{
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};

use Syntactic::Text::Patch as Patch;
