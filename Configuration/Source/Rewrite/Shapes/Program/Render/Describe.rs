//! # Rewrite::Shapes::Program::Render::Describe: a readable name for the shape, used in the refusal message

/// A readable name for the shape, used in the refusal message.
pub(crate) fn Fn(Find: &Find) -> String {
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

use crate::Rewrite::Shapes::Program::Contract::Find::ContractFind as Find;
