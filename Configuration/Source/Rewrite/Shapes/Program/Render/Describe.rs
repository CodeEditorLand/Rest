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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::{Patch, Rewrite::Shapes::Program::Contract::Find::Enum as Find};
