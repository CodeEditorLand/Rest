//! # Rewrite::Shapes::Program::Render::Describe


/// A readable name for the shape, used in the refusal message.
pub(crate) fn Fn(Find:&Find) -> String {
	match Find {
		Find::Module => String::from("the module"),

		Find::New_Expression(Callee) => format!("new {Callee}(...)"),

		Find::Call_Statement(Callee) => format!("{Callee}(...)"),

		Find::Member_Call_Statement(Object, Property) => {
			format!("{Object}.{Property}(...)")
		},

		Find::Variable_Await_Call(Name, Callee) => {
			format!("const {Name} = await {Callee}(...)")
		},

		Find::Variable_Await_Import(Name) => {
			format!("const {Name} = await import(...)")
		},

		Find::Variable_New(Name, Callee) => {
			format!("const {Name} = new {Callee}(...)")
		},

		Find::Variable_Promise(Property) => {
			format!("a destructuring of Promise.all naming {Property}")
		},

		Find::Method(Name) => format!("the method {Name}(...)"),
	}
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
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
