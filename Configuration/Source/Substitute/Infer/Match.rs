//! # Substitute::Infer::Match

/// Record one name's resolution, when it is not present.
pub(crate) fn Fn(
	Surface:&Surface,

	Side:&'static str,

	Name:&str,

	Gaps:&mut Vec<Gap>,
) {
	match Surface.Names.contains(Name) {
		true => {},

		false => {
			Gaps.push(Gap {
				Name:Name.to_string(),

				Resolution:match Surface.Opaque {
					true => Resolution::Unresolved,

					false => Resolution::Absent,
				},

				Side,
			});
		},
	}
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};

use crate::Substitute::{
	Infer::{
		Gap::Struct as Gap,
		Name::Fn as Name,
		Resolution::Enum as Resolution,
		Surface::Struct as Surface,
	},
	Type,
};
