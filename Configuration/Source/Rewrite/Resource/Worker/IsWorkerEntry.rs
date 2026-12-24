//! # Rewrite::Resource::Worker::IsWorkerEntry

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;


/// Whether a relative URL names a worker entry.
pub(crate) fn Fn(Relative:&str) -> bool {
	let Path = Relative.split('?').next().unwrap_or("");

	Path.ends_with("WorkerMain.ts")
		|| Path.ends_with("WorkerMain.tsx")
		|| Path.ends_with("WorkerMain.js")
		|| Path.ends_with("Iframe.html")
}
