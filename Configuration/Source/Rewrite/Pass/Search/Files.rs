//! # Rewrite::Pass::Search::Files: every compiled-tree module that registers an upstream search service, derived from the one `Substitute::Contract::Registry` owner

/// Every compiled-tree module that registers an upstream search service,
/// derived from the one `Substitute::Contract::Registry` owner: the
/// `searchService` contracts are the electron-browser module registering
/// `SearchService` and the browser module registering `RemoteSearchService`
/// (the web-worker + File System Access provider used by the web workbench).
fn Owned() -> Vec<String> {
	crate::Substitute::Contract::Registry::ForService::Fn("searchService")
		.into_iter()
		.map(|Each| Each.OriginalModule)
		.collect()
}

/// Rewrite the owned search service modules under `Root` to register the
/// Mountain provider only on a `LandHost` build (the Tauri-rendered
/// workbench). The Node server, the server-served `Remote` and `Headless`
/// routes and the Browser/Node shells are `StockUpstream` and keep the
/// upstream search service; the extension-host-only flavours are
/// `NoWorkbench`. A non-`LandHost` tree that still carries the Land shim
/// marker is refused, so the stock server can never serve the Land search
/// relay.
///
/// On `LandHost`, each upstream module is parsed with OXC and recognised by
/// its `registerSingleton(ISearchService, SearchService|RemoteSearchService,
/// ...)` call, not by a literal compiled-text anchor. The replacement is a
/// whole module, so once the call is found the compiled `Search/Service`
/// module replaces the file; the shim registers `LandSearchProvider` and its
/// `OwnerGate` refuses the stock ext-host `NativeExtHostSearch` registration
/// for the same scheme/type, while other schemes and AI text search stay
/// stock-owned. A module that is absent from the tree (for example the
/// browser module in an Electron-only tree) is skipped without a report row.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	Apply(Root, Active_Service_Owner())
}

/// Apply the search-provider rewrite for one explicit service owner.
pub(crate) fn Apply(Root: &Path, Owner: ServiceOwner) -> Report {
	let mut Result = Report::default();

	if Owner != ServiceOwner::LandHost {
		Refuse_Stale(Root, &mut Result);

		return Result;
	}

	for Module in Owned() {
		Rewrite(Root, &Module, &mut Result);
	}

	Result
}

/// Refuse a non-`LandHost` tree that still serves a Land search-shim module.
fn Refuse_Stale(Root: &Path, Result: &mut Report) {
	for Module in Owned() {
		let Path = Root.join(&Module);

		let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
			continue;
		};

		if Text.contains(Marker) {
			Result.Refused.push(format!(
				"{}: the tree carries the Land search shim on a non-LandHost \
				 variant (the Node server and server-served routes keep the \
				 stock RemoteSearchService); rebuild the tree Clean to restore \
				 the upstream module",
				Path.display()
			));
		}
	}
}

/// Rewrite one owned module when it exists under `Root`.
fn Rewrite(Root: &Path, Module: &str, Result: &mut Report) {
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
				match Hosted::File::Writes::WriteChanged::Fn(&Path, &Service) {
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
		let mut Finder = Finder { Found: false };

		Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

		if Finder.Found {
			match Hosted::File::Writes::WriteChanged::Fn(&Path, &Replacement()) {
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
	Found: bool,
}

impl<'a> Visit<'a> for Finder {
	fn visit_call_expression(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>,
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

		assert!(Modules.iter().any(|Each| {
			Each.as_str()
				== "vs/workbench/services/search/electron-browser/searchService.js"
		}));

		assert!(Modules.iter().any(|Each| {
			Each.as_str()
				== "vs/workbench/services/search/browser/searchService.js"
		}));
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

use crate::{
	Flavor::ServiceOwner::{Of_Process as Active_Service_Owner, ServiceOwner},
	Rewrite::Pass::Search::{
		Marker::Const as Marker,
		Replacement::Fn as Replacement,
		Report::SearchReportRow as Report,
	},
};
