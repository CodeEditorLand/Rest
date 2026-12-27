//! # Rewrite::Shapes::Program::Apply::Apply

/// Apply the program set that owns `Module`, if one does.
pub fn Fn(
	Module:&str,

	Text:&str,

	Drag:Option<&crate::Rewrite::Shapes::Drag::Selectors::Struct>,
) -> Option<Effect> {
	let Entry = Sets.iter().find(|(Suffix, ..)| Module.ends_with(Suffix))?;

	let (_, Name, Marker, Steps) = *Entry;

	match Name {
		"drag" => {
			let Empty =
				crate::Rewrite::Shapes::Drag::Selectors::Struct::default();

			let Values = crate::Rewrite::Shapes::Drag::Values::Fn(match Drag {
				Some(Each) => Each,

				None => &Empty,
			});

			let Pairs:[(&str, &str); 2] = [
				(Values[0].0, Values[0].1.as_str()),
				(Values[1].0, Values[1].1.as_str()),
			];

			Some(Effect::Of(Name, Fn_Values(Text, Marker, Steps(), &Pairs)))
		},

		_ => Some(Effect::Of(Name, Sibling_Fn(Text, Marker, Steps()))),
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

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Apply::Fn_Values::Fn as Fn_Values,
		Configure::Drag::Fn as Drag,
		Contract::{Effect::Enum as Effect, Sets::Const as Sets},
		Fn as Sibling_Fn,
	},
};
