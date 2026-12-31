//! # Rewrite::Pass::Search::Files

/// Every compiled-tree module that registers an upstream search service,
/// derived from the one `Substitute::Contract::Registry` owner: the
/// `searchService` contracts are the electron-browser module registering
/// `SearchService` and the browser module registering `RemoteSearchService`
/// (the web-worker + File System Access provider used by the web workbench).
/// Both are replaced by the same compiled `Search/Service` shim, so desktop,
/// web, server, IPC and embedded flavours share one Mountain-backed provider
/// instead of each flavour keeping its own upstream provider path.
fn Owned() -> Vec<String> {
	crate::Substitute::Contract::Registry::ForService::Fn("searchService")
		.into_iter()
		.map(|Each| Each.OriginalModule)
		.collect()
}

/// Rewrite every owned search service module under `Root` to register the
/// Mountain provider as the single owner of `file`-scheme file/text search
/// (the compiled shim always registers `LandSearchProvider` and its
/// `OwnerGate` refuses the stock ext-host `NativeExtHostSearch` registration
/// for the same scheme/type; other schemes and AI text search stay stock-owned).
///
/// Each upstream module is parsed with OXC and recognised by its
/// `registerSingleton(ISearchService, SearchService|RemoteSearchService, ...)`
/// call, not by a literal compiled-text anchor. The replacement is a whole
/// module, so once the call is found the compiled `Search/Service` module
/// replaces the file. A module that is absent from the tree (for example the
/// browser module in an Electron-only tree) is skipped without a report row.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Result = Report::default();

	for Module in Owned() {
		Rewrite(Root, &Module, &mut Result);
	}

	Result
}

/// Rewrite one owned module when it exists under `Root`.
fn Rewrite(Root:&Path, Module:&str, Result:&mut Report) {
	let Path = Root.join(Module);

	let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
		return;
	};

	if Text.contains(Marker) {
		// The whole module is our replacement; rewrite it when the replacement
		// changed (the live watch updates the tree without a rebuild).
		let Service = Replacement();

		match Text.trim_end() == Service.trim_end() {
			true => {
				Result.Unchanged += 1;
			},

			false => {
				match Hosted::File::WriteChanged::Fn(&Path, &Service) {
					Ok(true) => {
						let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

						Result.Written.push(Path)
					},

					Ok(false) => Result.Unchanged += 1,

					Err(Cause) => {
						Result
							.Refused
							.push(format!("{}: {Cause}", Path.display()))
					},
				}
			},
		}

		return;
	}

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, &Text, Module);

	if !Parsed.diagnostics.has_errors() {
		let mut Finder = Finder { Found:false };

		Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

		if Finder.Found {
			match Hosted::File::WriteChanged::Fn(&Path, &Replacement()) {
				Ok(true) => {
					let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

					Result.Written.push(Path)
				},

				Ok(false) => Result.Unchanged += 1,

				Err(Cause) => {
					Result.Refused.push(format!("{}: {Cause}", Path.display()))
				},
			}

			return;
		}
	}

	println!(
		"warn\tsearch: {} does not parse or does not carry the upstream \
		 registerSingleton(ISearchService, SearchService|RemoteSearchService, \
		 ...) registration; the Mountain search provider was not registered",
		Path.display()
	);

	Result.Unchanged += 1;
}

struct Finder {
	Found:bool,
}

impl<'a> Visit<'a> for Finder {
	fn visit_call_expression(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>,
	) {
		if !self.Found {
			if let Expression::Identifier(Callee) = &It.callee {
				if Callee.name.as_str() == "registerSingleton"
					&& It.arguments.len() >= 2
				{
					if matches!(
						&It.arguments[0],

						Argument::Identifier(Ident) if Ident.name.as_str() == "ISearchService"
					) && matches!(
						&It.arguments[1],

						Argument::Identifier(Ident)
							if Ident.name.as_str() == "SearchService"
								|| Ident.name.as_str() == "RemoteSearchService"
					) {
						self.Found = true;
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Owned_Derives_The_Two_Search_Service_Modules() {
		let Modules = super::Owned();

		assert_eq!(Modules.len(), 2);

		assert!(
			Modules
				.iter()
				.any(|Each| Each.as_str()
					== "vs/workbench/services/search/electron-browser/searchService.js")
		);

		assert!(
			Modules.iter().any(|Each| Each.as_str()
				== "vs/workbench/services/search/browser/searchService.js")
		);
	}
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression},
	},
	Traverse::{Visit, walk},
};

use crate::Rewrite::Pass::Search::{
	Marker::Const as Marker,
	Replacement::Fn as Replacement,
	Report::SearchReportRow as Report,
};
