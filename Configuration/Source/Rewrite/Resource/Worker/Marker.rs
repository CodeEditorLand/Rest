//! # Rewrite::Resource::Worker::Marker: the marker the worker-URL rewrite leaves behind

/// The marker the worker-URL rewrite leaves behind.
pub const Const: &str = Store::Foundation::Vocabulary::Marker::Worker::Const;

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression, NewExpression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Witness::Fn as Witness,
};
