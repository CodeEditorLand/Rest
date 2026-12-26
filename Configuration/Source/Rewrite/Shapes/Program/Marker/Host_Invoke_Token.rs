//! # Rewrite::Shapes::Program::Marker::Host_Invoke_Token

/// The placeholder the boot programs use for the host template's `Invoke`
/// binding; `Template` substitutes it from the active `HostTemplate` row.
pub const Const:&str = "__LAND_HOST_INVOKE__";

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
