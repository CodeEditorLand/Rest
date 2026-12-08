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

use Library::{Realize, Substitute};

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
		Realize::Outcome::Realized(Library::Disable::Body.to_string())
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
			Library::Replace::NodeModulesMarker
		))
	);
}

#[test]
fn WorkbenchStartupIsRefusedUntilAPayloadIsSelected() {
	match Fn(
		"vs/code/electron-browser/workbench/workbench.js",
		"const a = 1;\n",
	) {
		Realize::Outcome::Refused(Reason) => {
			assert!(Reason.contains("payload"));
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

			assert!(Each.contains(Library::Sequential::Marker));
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

			assert!(Each.contains(Library::StaticBlock::Marker));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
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
		},
	);

	assert_eq!(Outcome, Realize::Outcome::Unchanged);
}
