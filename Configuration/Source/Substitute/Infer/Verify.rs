//! # Substitute::Infer::Verify: the names a contract requires that a module does not establish

/// The names a contract requires that a module does not establish.
///
/// An empty result is verification; it is not a claim that the two modules
/// behave alike. A gap whose resolution is `Unresolved` is a demand for the
/// re-export graph, not a refusal.
pub fn Fn(
	Each: &Type::Substitution::TypeSubstitution,

	Original: &Surface,

	Provider: &Surface,
) -> Vec<Gap> {
	let mut Gaps: Vec<Gap> = Vec::new();

	for Binding in &Each.Exports {
		Match(Original, "Original", &Binding.Original, &mut Gaps);

		Match(Provider, "Provider", &Binding.Replacement, &mut Gaps);
	}

	// An `export *` never forwards `default`, so an open surface cannot make a
	// required default present. It is absent, not unresolved.
	match Each.IncludeDefault && !Provider.Default {
		true => {
			Gaps.push(Gap {
				Name: "default".to_string(),

				Resolution: Resolution::Absent,

				Side: "Provider",
			});
		},

		false => {},
	}

	Gaps
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{Declaration, ImportOrExportKind, ModuleExportName, Statement},
};

use crate::Substitute::{
	Infer::{
		Gap::InferGap as Gap,
		Match::Fn as Match,
		Name::Fn as Name,
		Resolution::InferResolution as Resolution,
		Surface::InferSurface as Surface,
	},
	Type,
};
