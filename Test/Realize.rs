//! # Test::Realize: one module, one owner, one answer
//!
//! ## Contract
//!
//! - Suite over `Realize::Fn(<Module>, <Text>, <Context>) -> Outcome`: a
//!   disabled module becomes inert, a substituted module becomes a re-export, a
//!   CSS import becomes a loader call, a dangling source map is removed,
//!   package paths are rewritten, the desktop barrel becomes a loader, a static
//!   block self-reference becomes `this`, compatible operations compose on one
//!   module, and an unowned module is `NotOwned`.
//! - `MUST` refuse a workbench module without its loader construction as
//!   `Refused(<Reason>)` naming the base URL (mechanism: `Outcome::Refused`).
//! - `MUST` keep a bundled product's static CSS imports `NotOwned` and its
//!   barrel `Unchanged` (mechanism: `Context::Bundled`).
//! - `MUST` let the selected service list decide substitution, not the
//!   contract's module path (mechanism: `Context::Services`).
//! - `MUST` continue past an already-satisfied operation to a later one
//!   (mechanism: `Outcome::Realized`).
//!
//! ## Limits
//!
//! - Uses synthetic module text and `Configure::Witness`, `Disable::Witness`
//!   and `Sequential::Witness`; no real upstream module is realised.
//! - `MapExists` is false in every context this suite builds.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryRest::{Realize, Substitute};

/// The contracts this test product selected.
fn Contracts() -> Vec<Substitute::Type::Substitution> {
	Substitute::Contract::Registry()
}

/// Realise one module with no sibling map.
fn Fn(Module:&str, Text:&str) -> Realize::Outcome {
	Realize::Fn(
		Module,
		Text,
		&Realize::Context {
			Bundled:false,

			Configure:&LibraryRest::Configure::Witness(),

			Contracts:&Contracts(),

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness(),

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	)
}

/// A disabled contribution becomes the inert `Disable::Body`.
#[test]
fn DisabledModuleBecomesInert() {
	assert_eq!(
		Fn(
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Realize::Outcome::Realized(LibraryRest::Disable::Body.to_string())
	);
}

/// A substituted service module becomes the re-export text.
#[test]
fn SubstitutedModuleBecomesAReExport() {
	assert_eq!(
		Fn(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"export class ElectronIPCMainProcessService {}\n",
		),
		Realize::Outcome::Realized(
			concat!(
				"export { TauriMainProcessService as \
				 ElectronIPCMainProcessService } ",
				"from \"./TauriMainProcessService.js\";\n",
			)
			.to_string()
		)
	);
}

/// A side-effect CSS import becomes the loader call.
#[test]
fn CSSImportBecomesALoaderCall() {
	assert_eq!(
		Fn("vs/editor/common/module.js", "import './a.css';\n"),
		Realize::Outcome::Realized(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\", import.meta.url).pathname);\n"
				.to_string()
		)
	);
}

/// A dangling source-map comment is removed.
#[test]
fn DanglingSourceMapIsRemoved() {
	assert_eq!(
		Fn(
			"vs/editor/common/module.js",
			"code();\n//# sourceMappingURL=module.js.map\n"
		),
		Realize::Outcome::Realized("code();\n".to_string())
	);
}

/// Package paths are shortened and the marker prepended.
#[test]
fn PackagePathsAreRewritten() {
	assert_eq!(
		Fn(
			"vs/base/common/network.js",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
		),
		Realize::Outcome::Realized(format!(
			"{}\nconst nodeModulesPath = 'vs/../node_modules';\n",
			LibraryRest::Replace::NodeModulesMarker
		))
	);
}

/// A workbench module without the loader construction is refused with a reason
/// naming the base URL.
#[test]
fn WorkbenchStartupWithoutTheLoaderConstructionIsRefused() {
	match Fn(
		"vs/code/electron-browser/workbench/workbench.js",
		"const a = 1;\n",
	) {
		Realize::Outcome::Refused(Reason) => {
			assert!(Reason.contains("base URL"), "{}", Reason);
		},

		Other => {
			panic!("expected a refusal, got {:?}", Other);
		},
	}
}

/// A module no family owns is `NotOwned`.
#[test]
fn UnownedModuleIsNotOwned() {
	assert_eq!(
		Fn("vs/editor/common/model.js", "export const Model = 1;\n"),
		Realize::Outcome::NotOwned
	);
}

/// The desktop main barrel becomes a sequential loader.
#[test]
fn DesktopMainBarrelBecomesALoader() {
	match Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\nimport './b.js';\n",
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(Each.contains("await import(_Imports[_i])"));

			assert!(Each.contains(LibraryRest::Sequential::Marker));
		},

		Other => {
			panic!("expected a loader, got {:?}", Other);
		},
	}
}

/// A static block self-reference becomes `this`.
#[test]
fn StaticBlockSelfReferenceBecomesThis() {
	match Fn(
		"vs/workbench/services/thing/browser/thing.js",
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(Each.contains("this.start();"));

			assert!(Each.contains(LibraryRest::StaticBlock::Marker));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// CSS, package-path and source-map operations compose on one module.
#[test]
fn CompatibleOperationsComposeOnOneModule() {
	match Fn(
		"vs/editor/common/composed.js",
		concat!(
			"import './composed.css';\n",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
			"//# sourceMappingURL=composed.js.map\n",
		),
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(
				Each.contains("_LOAD_CSS_WORKER"),
				"the CSS import was realised"
			);

			assert!(
				Each.contains("'vs/../node_modules'"),
				"the package path was rewritten"
			);

			assert!(
				!Each.contains("sourceMappingURL"),
				"the dangling source map was removed"
			);
		},

		Other => {
			panic!("expected a composed realization, got {:?}", Other);
		},
	}
}

/// A bundled product keeps its static CSS import as `NotOwned`.
#[test]
fn BundledProductKeepsItsStaticCSSImports() {
	let Outcome = Realize::Fn(
		"vs/editor/common/theme.js",
		"import './theme.css';\n",
		&Realize::Context {
			Bundled:true,

			Configure:&LibraryRest::Configure::Witness(),

			Contracts:&Contracts(),

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness(),

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	);

	assert_eq!(
		Outcome,
		Realize::Outcome::NotOwned,
		"a bundled product keeps the static import for the bundler"
	);
}

/// An already-satisfied package-path operation does not stop the CSS rewrite.
#[test]
fn AnAlreadySatisfiedOperationDoesNotStopALaterOne() {
	match Fn(
		"vs/editor/common/theme.js",
		concat!(
			"/* __LAND_NODE_MODULES_PATH_PATCHED__ */\n",
			"import './theme.css';\n",
		),
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(
				Each.contains("_LOAD_CSS_WORKER"),
				"the CSS import was realised"
			);
		},

		Other => {
			panic!("expected a realization, got {:?}", Other);
		},
	}
}

/// A bundled barrel is `Unchanged`.
#[test]
fn BundledBarrelIsUnchanged() {
	let Outcome = Realize::Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\n",
		&Realize::Context {
			Bundled:true,

			Configure:&LibraryRest::Configure::Witness(),

			Contracts:&Contracts(),

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness(),

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	);

	assert_eq!(Outcome, Realize::Outcome::Unchanged);
}

/// A selected service decides, not the contract's module path.
#[test]
fn OnlyTheSelectedServiceIsSubstituted() {
	let Contracts = LibraryRest::Substitute::Contract::Registry();

	let Module = "vs/platform/ipc/electron-browser/mainProcessService.js";

	assert_eq!(
		Realize::Fn(
			Module,
			"export class ElectronIPCMainProcessService {}\n",
			&Realize::Context {
				Bundled:false,

				Configure:&LibraryRest::Configure::Witness(),

				Contracts:&Contracts,

				Defines:&[],

				Disable:&LibraryRest::Disable::Witness(),

				Drag:None,

				MapExists:false,

				Sequential:&LibraryRest::Sequential::Witness(),

				Services:&["telemetryService"],

				Skip:false,

				SkipUI:false,
			},
		),
		Realize::Outcome::NotOwned,
		"the module belongs to a service this product did not select"
	);

	let Selected = Realize::Fn(
		Module,
		"export class ElectronIPCMainProcessService {}\n",
		&Realize::Context {
			Bundled:false,

			Configure:&LibraryRest::Configure::Witness(),

			Contracts:&Contracts,

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness(),

			Services:&["mainProcessService"],

			Skip:false,

			SkipUI:false,
		},
	);

	assert!(
		matches!(Selected, Realize::Outcome::Realized(_)),
		"the selected service is realised: {:?}",
		Selected
	);
}
