//! # Rewrite::Shapes::Program::Apply::Apply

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
use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Program::Contract::Sets::Const as Sets;
use crate::Rewrite::Shapes::Program::Configure::Drag::Fn as Drag;
use crate::Rewrite::Shapes::Program::Apply::Fn_Values::Fn as Fn_Values;
use crate::Rewrite::Shapes::Program::Fn as Sibling_Fn;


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
			let Empty = crate::Rewrite::Shapes::Drag::Selectors::Struct::default();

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
