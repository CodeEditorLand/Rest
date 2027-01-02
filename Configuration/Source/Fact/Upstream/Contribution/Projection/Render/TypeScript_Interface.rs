//! # Fact::Upstream::Contribution::Projection::Render::TypeScript_Interface: one readonly TypeScript interface section
//!
//! ## Contract
//!
//! - `Fn(&str, &[(&str, &str, bool)]) -> TypeScript_ModuleSection`: renders one
//!   readonly interface section with the given member rows and optionality.
//!
//! ## Limits
//!
//! - Member rows are caller-supplied raw text; no type checking here.

/// Build one readonly TypeScript interface section with raw member rows.
pub(super) fn Fn(
	Name: &str,

	Members: &[(&str, &str, bool)],
) -> TypeScript_ModuleSection {
	let Rows: Vec<String> = Members
		.iter()
		.map(|(Field, Kind, Optional)| {
			let Suffix = match Optional {
				true => "?",
				false => "",
			};

			format!("readonly {Field}{Suffix}: {Kind};")
		})
		.collect();

	TypeScript_Section::Declaration(TypeScript_Patch_New(
		TypeScript_PatchBody {
			Name: Name.to_string(),
			Value: TypeScript_Value::Null,
			Kind: TypeScript_DeclareKind::Interface,
			Export: true,
			Doc: None,
			Type: None,
			Members: Rows,
		},
	))
}

use Syntactic::TypeScript::{
	Emit::Section as TypeScript_Section,
	Model::{
		Declare::{
			Kind::DeclareKindEnum as TypeScript_DeclareKind,
			Patch::{
				Body as TypeScript_PatchBody,
				New as TypeScript_Patch_New,
			},
		},
		Module::Section::ModuleSection as TypeScript_ModuleSection,
		Value::ModelValueEnum as TypeScript_Value,
	},
};
