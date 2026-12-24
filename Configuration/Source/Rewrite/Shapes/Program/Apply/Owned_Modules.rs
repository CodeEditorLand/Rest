//! # Rewrite::Shapes::Program::Apply::Owned_Modules


/// The tree-relative modules the program sets own (the one table `Apply`
/// reads), for a live watch to recompile from source before realising.
pub fn Fn() -> Vec<String> {
	Sets.iter().map(|(Suffix, ..)| format!("vs/{Suffix}")).collect()
}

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
use crate::Rewrite::Shapes::Program::Contract::Sets::Const as Sets;
