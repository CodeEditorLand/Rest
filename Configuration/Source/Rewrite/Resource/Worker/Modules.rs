//! # Rewrite::Resource::Worker::Modules

/// The tree-relative caller modules this rewrite owns, for a live watch to
/// recompile from source before realising.
pub const Const:&[&str] = &[
	"vs/editor/browser/services/editorWorkerService.js",
	"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
];

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression, NewExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk::walk_new_expression};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Patch,
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};
