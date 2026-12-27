//! # Rewrite::Shapes::Program::Marker::Checkpoint_Marker

/// The `Checkpoint` marker; its presence means the programs already ran.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Checkpoint;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
