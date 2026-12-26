//! # Rewrite::Resource::Worker::IsWorkerEntry

/// Whether a relative URL names a worker entry.
pub(crate) fn Fn(Relative:&str) -> bool {

	let Path = Relative.split('?').next().unwrap_or("");

	Path.ends_with("WorkerMain.ts")

		|| Path.ends_with("WorkerMain.tsx")

		|| Path.ends_with("WorkerMain.js")

		|| Path.ends_with("Iframe.html")
}

use oxc_allocator::Allocator;

use oxc_ast::ast::{Argument, Expression, NewExpression};

use oxc_ast_visit::{Visit, walk::walk_new_expression};

use oxc_span::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};
