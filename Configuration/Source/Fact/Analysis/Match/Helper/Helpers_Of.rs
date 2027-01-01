//! # Fact::Analysis::Match::Helper::Helpers_Of: collect helper parameters and call sites
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>, <Consts>, <Lines>) -> Helpers`: collects the
//!   same-file top-level `FunctionDeclaration` parameter names and the
//!   same-file call sites per helper callee, each argument resolved through
//!   `Extract::Argument::Value::Fn`.
//!
//! ## Limits
//!
//! - Only top-level `FunctionDeclaration`s with an identifier and binding
//!   identifier parameters are recorded.

/// Collect the same-file top-level `FunctionDeclaration` parameter names and
/// the same-file call sites per helper callee, each argument resolved through
/// `Extract::Argument::Value::Fn`.
pub(crate) fn Fn<'a>(
	Text: &'a str,

	Program: &Program<'a>,

	Consts: &bbtree::unsync::BBTreeMap<String, String>,

	Lines: &'a super::super::Extract::Index::ExtractIndexRow,
) -> Helpers {
	let mut Params: bbtree::unsync::BBTreeMap<String, Vec<String>> =
		bbtree::unsync::BBTreeMap::new();

	for One in &Program.body {
		let Statement::FunctionDeclaration(Fn_Decl) = One else {
			continue;
		};

		let Some(ID) = &Fn_Decl.id else {
			continue;
		};

		Params.insert(ID.name.to_string(), {
			let Eliminated: Vec<String> = Fn_Decl
				.params
				.items
				.iter()
				.filter_map(|Param| {
					match &Param.pattern {
						BindingPattern::BindingIdentifier(Ident) => {
							Some(Ident.name.to_string())
						},

						_ => None,
					}
				})
				.collect();

			Eliminated
		});
	}

	let mut Sites: Vec<(String, Site)> = Vec::new();

	let mut Collector = Site_Collector {
		Consts,

		Lines,

		Params: &Params,

		Sites: &mut Sites,

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Helpers { Params, Sites }
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{BindingPattern, Program, Statement},
	Traverse::Visit,
};

use super::{
	Helpers::HelperHelpers as Helpers,
	Site::HelperSite as Site,
	Site_Collector::HelperSite_Collector as Site_Collector,
};
