//! # Rewrite::Shapes::Program::Render::Template

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Placeholder::Const as Placeholder;
use crate::Rewrite::Shapes::Program::Marker::Host_Invoke_Token::Const as Host_Invoke_Token;
use crate::Rewrite::Shapes::Program::Render::Strip_Header::Fn as Strip_Header;
use crate::Rewrite::Shapes::Program::Render::Host_Invoke_Expression::Fn as Host_Invoke_Expression;


/// Substitute the matched source text for the template placeholder, and the
/// host invoke token for the active host template's `Invoke` binding.
///
/// The compiled program keeps its leading comment header (`// @ts-nocheck`
/// and the JSDoc block); that header is dropped first so an expression-shaped
/// program (`Icon/JoinShape`) splices as its bare expression and the anchor
/// matches the compiled module.
pub(crate) fn Fn(Program:&str, Anchor:&str) -> String {
	let Program = Strip_Header(Program);

	Program
		.replace(Placeholder, Anchor)
		.replace(Host_Invoke_Token, &Host_Invoke_Expression())
}
