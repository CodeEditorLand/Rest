//! # Rewrite::Shapes::Program::Marker::Host_Invoke_Token

/// The placeholder the boot programs use for the host template's `Invoke`
/// binding; `Template` substitutes it from the active `HostTemplate` row.
pub const Const:&str = "__LAND_HOST_INVOKE__";

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			ArrayPatternElement,
			BindingPattern,
			CallExpression,
			Expression,
			ExpressionStatement,
			MemberExpression,
			NewExpression,
			ObjectPattern,
			VariableDeclaration,
		},
		SourceType,
	},
	Traverse::{Visit, walk},
};

use Syntactic::Text::Patch as Patch;
