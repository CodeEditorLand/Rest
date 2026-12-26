//! # Rewrite::Shapes::Program::Contract::Placeholder

/// The placeholder a template program uses for the matched source text.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Program_Anchor;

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
