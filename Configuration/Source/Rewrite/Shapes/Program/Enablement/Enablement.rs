//! # Rewrite::Shapes::Program::Enablement::Enablement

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
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_Steps::Const as Enablement_Steps;


/// The `Enablement` programs and shapes; the set is named `storage` in `Sets`
/// because its module is the storage service and it carries the overlay reads
/// too.
pub fn Fn() -> &'static [Step] { &Enablement_Steps }
