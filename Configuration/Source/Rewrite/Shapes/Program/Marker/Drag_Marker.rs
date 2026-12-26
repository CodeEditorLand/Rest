//! # Rewrite::Shapes::Program::Marker::Drag_Marker

/// The `Drag` marker; its presence means the program already ran.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Titlebar_Drag;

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
