//! # Substitute::Infer::Verify

use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;
use crate::Substitute::Infer::Surface::Struct as Surface;
use crate::Substitute::Infer::Resolution::Enum as Resolution;
use crate::Substitute::Infer::Gap::Struct as Gap;
use crate::Substitute::Infer::Name::Fn as Name;
use crate::Substitute::Infer::Match::Fn as Match;


/// The names a contract requires that a module does not establish.
///
/// An empty result is verification; it is not a claim that the two modules
/// behave alike. A gap whose resolution is `Unresolved` is a demand for the
/// re-export graph, not a refusal.
pub fn Fn(
	Each:&Type::Substitution::Struct,

	Original:&Surface,

	Provider:&Surface,
) -> Vec<Gap> {
	let mut Gaps:Vec<Gap> = Vec::new();

	for Binding in &Each.Exports {
		Match(Original, "Original", &Binding.Original, &mut Gaps);

		Match(Provider, "Provider", &Binding.Replacement, &mut Gaps);
	}

	// An `export *` never forwards `default`, so an open surface cannot make a
	// required default present. It is absent, not unresolved.
	match Each.IncludeDefault && !Provider.Default {
		true => {
			Gaps.push(Gap {
				Name:"default".to_string(),

				Resolution:Resolution::Absent,

				Side:"Provider",
			});
		},

		false => {},
	}

	Gaps
}
