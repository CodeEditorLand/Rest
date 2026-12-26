//! # Rewrite::Shapes::Program::Marker::Enablement_Marker

/// The `Enablement` marker; its presence means the programs already ran.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Enablement;

use oxc_allocator::Allocator;

use oxc_ast::ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::Patch;
