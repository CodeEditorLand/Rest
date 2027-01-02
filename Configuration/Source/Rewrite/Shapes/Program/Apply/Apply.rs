//! # Rewrite::Shapes::Program::Apply::Apply: apply the program set that owns `Module`, if one does

/// Apply the program set that owns `Module`, if one does.
pub fn Fn(
	Module: &str,

	Text: &str,

	Drag: Option<&crate::Rewrite::Shapes::Drag::Selectors::DragSelectors>,
) -> Option<Effect> {
	let Entry = Sets.iter().find(|(Suffix, ..)| Module.ends_with(*Suffix))?;

	let (_, Name, Marker, Steps) = *Entry;

	match Name {
		"drag" => {
			let Empty =
				crate::Rewrite::Shapes::Drag::Selectors::DragSelectors::default(
				);

			let Values = crate::Rewrite::Shapes::Drag::Values::Fn(match Drag {
				Some(Each) => Each,

				None => &Empty,
			});

			let Pairs: [(&str, &str); 2] = [
				(Values[0].0, Values[0].1.as_str()),
				(Values[1].0, Values[1].1.as_str()),
			];

			Some(Effect::Of(Name, Fn_Values(Text, Marker, Steps(), &Pairs)))
		},

		_ => Some(Effect::Of(Name, Sibling_Fn(Text, Marker, Steps()))),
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

use crate::Rewrite::Shapes::Program::{
	Apply::Fn_Values::Fn as Fn_Values,
	Configure::Drag::Fn as Drag,
	Contract::{Effect::ContractEffectEnum as Effect, Sets::Const as Sets},
	Fn as Sibling_Fn,
};
