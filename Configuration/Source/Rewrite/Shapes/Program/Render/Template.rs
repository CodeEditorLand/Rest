//! # Rewrite::Shapes::Program::Render::Template: substitute the matched source text for the template placeholder, and the host invoke token for the active host template's `Invoke` binding

/// Substitute the matched source text for the template placeholder, and the
/// host invoke token for the active host template's `Invoke` binding.
///
/// The compiled program keeps its leading comment header (`// @ts-nocheck`
/// and the JSDoc block); that header is dropped first so an expression-shaped
/// program (`Icon/JoinShape`) splices as its bare expression and the anchor
/// matches the compiled module.
///
/// The substitution is AST-guided: only placeholder identifiers and literals
/// are replaced, through `Rewrite::Ast::Placeholder`, so a token that happens
/// to appear in ordinary template text is not rewritten by accident.
///
/// The placeholder pass parses CommonJS TypeScript first and retries as module
/// TypeScript on a parse failure, so top-level `await` and `import.meta` in a
/// program fragment substitute too.
pub(crate) fn Fn(Program: &str, Anchor: &str) -> String {
	let Host_Invoke = Host_Invoke_Expression();

	Substitute_Without_Header(
		Program,
		&[(Placeholder_Token, Anchor), (Host_Invoke_Token, Host_Invoke)],
	)
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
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
	},
};

use crate::Rewrite::{
	Ast::Placeholder::Fn_Without_Header as Substitute_Without_Header,
	Shapes::Program::{
		Contract::Placeholder::Const as Placeholder_Token,
		Marker::Host_Invoke_Token::Const as Host_Invoke_Token,
		Render::Host_Invoke_Expression::Fn as Host_Invoke_Expression,
	},
};
