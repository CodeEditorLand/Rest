//! # Test::Realize: one module, one owner, one answer
//!
//! ## What this is
//!
//! `Realize::Fn` over one module per family: disabled, substituted, CSS import,
//! source-map comment, package paths, the workbench, and an unowned module.
//!
//! ## Why it exists
//!
//! A dispatcher is only worth having if its order is asserted. Disabling before
//! substitution and substitution before the text passes are the two orders that
//! matter, and a module claimed by no family must say so rather than return its
//! own text as if it had been realised.
//!
//! ## What it refuses
//!
//! - An assertion that only checks "something changed": each case compares the
//!   text a specific family produces.
//! - A fabricated map sibling: `MapExists` is stated per case.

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

use Rest::{Realize, Substitute};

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
			Contracts:&Contracts(),

			MapExists:false,

			Bundled:false,

			Disable:&Rest::Disable::Witness(),

			Configure:&Rest::Configure::Witness(),

			Defines:&[],

			Sequential:&Rest::Sequential::Witness(),

			Services:&[],
		},
	)
}

#[test]
fn DisabledModuleBecomesInert() {
	assert_eq!(
		Fn(
			"vs/workbench/contrib/update/browser/update.contribution.js",
			"export function register() {}\n",
		),
		Realize::Outcome::Realized(Rest::Disable::Body.to_string())
	);
}

#[test]
fn SubstitutedModuleBecomesAReExport() {
	assert_eq!(
		Fn(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"export class ElectronIPCMainProcessService {}\n",
		),
		Realize::Outcome::Realized(
			concat!(
				"export {\n",
				"\tTauriMainProcessService as ElectronIPCMainProcessService,\n",
				"} from \"./TauriMainProcessService.js\";\n",
			)
			.to_string()
		)
	);
}

#[test]
fn CssImportBecomesALoaderCall() {
	assert_eq!(
		Fn("vs/editor/common/module.js", "import './a.css';\n"),
		Realize::Outcome::Realized(
			"window._LOAD_CSS_WORKER?.(new \
			 URL(\"./a.css\",import.meta.url).pathname);\n"
				.to_string()
		)
	);
}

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

#[test]
fn PackagePathsAreRewritten() {
	assert_eq!(
		Fn(
			"vs/base/common/network.js",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
		),
		Realize::Outcome::Realized(format!(
			"{}\nconst nodeModulesPath = 'vs/../node_modules';\n",
			Rest::Replace::NodeModulesMarker
		))
	);
}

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

#[test]
fn UnownedModuleIsNotOwned() {
	assert_eq!(
		Fn("vs/editor/common/model.js", "export const Model = 1;\n"),
		Realize::Outcome::NotOwned
	);
}

#[test]
fn DesktopMainBarrelBecomesALoader() {
	match Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\nimport './b.js';\n",
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(Each.contains("await import('./a.js')"));

			assert!(Each.contains(Rest::Sequential::Marker));
		},

		Other => {
			panic!("expected a loader, got {:?}", Other);
		},
	}
}

#[test]
fn StaticBlockSelfReferenceBecomesThis() {
	match Fn(
		"vs/workbench/services/thing/browser/thing.js",
		"class A {\n    static {\n        A.start();\n    }\n}\n",
	) {
		Realize::Outcome::Realized(Each) => {
			assert!(Each.contains("this.start();"));

			assert!(Each.contains(Rest::StaticBlock::Marker));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn CompatibleOperationsComposeOnOneModule() {
	let Code = concat!(
		"import './composed.css';\n",
		"const nodeModulesPath = 'vs/../../node_modules';\n",
		"//# sourceMappingURL=composed.js.map\n",
	);

	match Fn("vs/editor/common/composed.js", Code) {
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

#[test]
fn BundledProductKeepsItsStaticCssImports() {
	let Outcome = Realize::Fn(
		"vs/editor/common/theme.js",
		"import './theme.css';\n",
		&Realize::Context {
			Contracts:&Contracts(),

			MapExists:false,

			Bundled:true,

			Disable:&Rest::Disable::Witness(),

			Configure:&Rest::Configure::Witness(),

			Defines:&[],

			Sequential:&Rest::Sequential::Witness(),

			Services:&[],
		},
	);

	assert_eq!(
		Outcome,
		Realize::Outcome::NotOwned,
		"a bundled product keeps the static import for the bundler"
	);
}

#[test]
fn AnAlreadySatisfiedOperationDoesNotStopALaterOne() {
	let Code = concat!(
		"/* __LAND_NODE_MODULES_PATH_PATCHED__ */\n",
		"import './theme.css';\n",
	);

	match Fn("vs/editor/common/theme.js", Code) {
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

#[test]
fn BundledBarrelIsUnchanged() {
	let Outcome = Realize::Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\n",
		&Realize::Context {
			Contracts:&Contracts(),

			MapExists:false,

			Bundled:true,

			Disable:&Rest::Disable::Witness(),

			Configure:&Rest::Configure::Witness(),

			Defines:&[],

			Sequential:&Rest::Sequential::Witness(),

			Services:&[],
		},
	);

	assert_eq!(Outcome, Realize::Outcome::Unchanged);
}

/// A selected service decides, not the contract's module path.
#[test]
fn OnlyTheSelectedServiceIsSubstituted() {
	let Contracts = Rest::Substitute::Contract::Registry();

	let Module = "vs/platform/ipc/electron-browser/mainProcessService.js";

	let Chosen = Realize::Fn(
		Module,
		"export class ElectronIPCMainProcessService {}\n",
		&Realize::Context {
			Contracts:&Contracts,

			MapExists:false,

			Bundled:false,

			Disable:&Rest::Disable::Witness(),

			Configure:&Rest::Configure::Witness(),

			Defines:&[],

			Sequential:&Rest::Sequential::Witness(),

			Services:&["telemetryService"],
		},
	);

	assert_eq!(
		Chosen,
		Realize::Outcome::NotOwned,
		"the module belongs to a service this product did not select"
	);

	let Selected = Realize::Fn(
		Module,
		"export class ElectronIPCMainProcessService {}\n",
		&Realize::Context {
			Contracts:&Contracts,

			MapExists:false,

			Bundled:false,

			Disable:&Rest::Disable::Witness(),

			Configure:&Rest::Configure::Witness(),

			Defines:&[],

			Sequential:&Rest::Sequential::Witness(),

			Services:&["mainProcessService"],
		},
	);

	assert!(
		matches!(Selected, Realize::Outcome::Realized(_)),
		"the selected service is realised: {:?}",
		Selected
	);
}
