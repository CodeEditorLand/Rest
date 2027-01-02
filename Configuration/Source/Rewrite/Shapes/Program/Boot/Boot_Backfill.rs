//! # Rewrite::Shapes::Program::Boot::Boot_Backfill: the generated gallery constant is placed in the boot scope before the backfill fragment that installs it when the product document omits the gallery

/// The generated gallery constant (from the authored product document) is
/// placed in the same boot scope immediately before the backfill fragment,
/// which installs it only when the compiled product document omits the gallery.
pub(crate) const Const: &str =
	concat!(Program!("Boot/GalleryProduct"), Program!("Boot/Backfill"));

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

use crate::Rewrite::Shapes::Program::Program;
