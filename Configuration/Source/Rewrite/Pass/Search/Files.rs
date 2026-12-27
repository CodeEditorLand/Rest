//! # Rewrite::Pass::Search::Files

/// Rewrite the search service module under `Root` to register the Mountain
/// provider.
///
/// The upstream module is parsed with OXC and recognised by its
/// `registerSingleton(ISearchService, SearchService, ...)` call, not by a
/// literal compiled-text anchor. The replacement is a whole module, so once
/// the call is found the compiled `Search/Service` module replaces the file.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root
		.join("vs/workbench/services/search/electron-browser/searchService.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		// The whole module is our replacement; rewrite it when the replacement
		// changed (the live watch updates the tree without a rebuild).
		let Service = Replacement();

		match Text.trim_end() == Service.trim_end() {
			true => {
				return Report { Written:Vec::new(), Unchanged:1 };
			},

			false => {
				if std::fs::write(&Path, Service).is_ok() {
					return Report { Written:vec![Path], Unchanged:0 };
				}

				return Report::default();
			},
		}
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		&Text,
		"vs/workbench/services/search/electron-browser/searchService.js",
	);

	if !Parsed.diagnostics.has_errors() {
		let mut Finder = Finder { Found:false };

		Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

		if Finder.Found {
			let Service = Replacement();

			if std::fs::write(&Path, Service).is_ok() {
				return Report { Written:vec![Path], Unchanged:0 };
			}

			return Report::default();
		}
	}

	println!(
		"warn\tsearch: {} does not parse or does not carry the upstream \
		 registerSingleton(ISearchService, SearchService, ...) registration; \
		 the Mountain search provider was not registered",
		Path.display()
	);

	Report { Written:Vec::new(), Unchanged:1 }
}

struct Finder {
	Found:bool,
}

impl<'a> Visit<'a> for Finder {
	fn visit_call_expression(&mut self, It:&Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>) {
		if !self.Found {
			if let Expression::Identifier(Callee) = &It.callee {
				if Callee.name.as_str() == "registerSingleton"
					&& It.arguments.len() >= 2
				{
					let First = matches!(
						&It.arguments[0],

						Argument::Identifier(Ident) if Ident.name.as_str() == "ISearchService"
					);

					let Second = matches!(
						&It.arguments[1],

						Argument::Identifier(Ident) if Ident.name.as_str() == "SearchService"
					);

					if First && Second {
						self.Found = true;
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use crate::Rewrite::Pass::Search::{
	Marker::Const as Marker,
	Replacement::Fn as Replacement,
	Report::Struct as Report,
};
