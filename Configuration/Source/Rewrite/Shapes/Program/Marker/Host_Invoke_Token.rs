//! # Rewrite::Shapes::Program::Marker::Host_Invoke_Token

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


/// The placeholder the boot programs use for the host template's `Invoke`
/// binding; `Template` substitutes it from the active `HostTemplate` row.
pub const Const:&str = "__LAND_HOST_INVOKE__";
