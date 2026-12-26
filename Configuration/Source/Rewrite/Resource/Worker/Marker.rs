//! # Rewrite::Resource::Worker::Marker

/// The marker the worker-URL rewrite leaves behind.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Worker;

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, Expression, NewExpression};

use oxc_ast_visit::{Visit, walk::walk_new_expression};

use oxc_span::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};
