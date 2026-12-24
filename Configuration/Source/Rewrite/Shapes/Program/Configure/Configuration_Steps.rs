//! # Rewrite::Shapes::Program::Configure::Configuration_Steps


/// The programs and shapes for the two `IConfigurationService` implementations.
pub(crate) const Const:[Step; 1] = [Step {
	Find:Find::Method("getValue"),

	Place:Place::Before,

	Path:"Configuration/Overlay",

	Program:Configuration_Overlay,
}];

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
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Contract::Place::Enum as Place;
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Configure::Configuration_Overlay::Const as Configuration_Overlay;
