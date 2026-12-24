//! # Rewrite::Resource::Worker::Modules


/// The tree-relative caller modules this rewrite owns, for a live watch to
/// recompile from source before realising.
pub const Const:&[&str] = &[
	"vs/editor/browser/services/editorWorkerService.js",
	"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
];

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
