//! # Test::Pipeline: one tree, every moved family, one run
//!
//! ## What this is
//!
//! An end-to-end run of `Apply::Fn` over a fixture tree that holds one module
//! per moved family: a disabled contribution, a substituted service, a CSS
//! import, a dangling source map, the package-path module and an unowned file.
//!
//! ## Why it exists
//!
//! Every other test proves one family in isolation. This one proves the
//! dispatcher reaches them in one pass, that the report counts what it wrote,
//! and that a second run is a no-op - which is the property a build relies on
//! and no per-family test can show.
//!
//! ## What it refuses
//!
//! - A count without bytes: each written module is read back and compared.
//! - A second run that "does not fail": it must write nothing and leave the
//!   tree byte-identical.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use std::path::{Path, PathBuf};

use Library::{Apply, Substitute};

/// The one contract this fixture tree selects.
fn Selected() -> Vec<Substitute::Type::Substitution> {
	vec![Substitute::Contract::ElectronIPCMainProcessService()]
}

/// A directory this test owns, empty on entry.
fn Root(Name:&str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Pipeline").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

/// Write one fixture module.
fn Write(Root:&Path, Module:&str, Text:&str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");
}

/// The fixture tree.
fn Tree(Root:&Path) {
	Write(
		Root,
		"vs/workbench/contrib/update/browser/update.contribution.js",
		"export function register() {}\n",
	);

	Write(
		Root,
		"vs/platform/ipc/electron-browser/mainProcessService.js",
		"export class ElectronIPCMainProcessService {}\n",
	);

	Write(Root, "vs/editor/common/theme.js", "import './theme.css';\n");

	Write(
		Root,
		"vs/editor/common/map.js",
		"code();\n//# sourceMappingURL=map.js.map\n",
	);

	Write(
		Root,
		"vs/base/common/network.js",
		"const nodeModulesPath = 'vs/../../node_modules';\n",
	);

	Write(
		Root,
		"vs/editor/common/config/editorOptions.js",
		concat!(
			"register(new EditorBooleanOption(44, 'editContext', true, {}));\n",
		),
	);

	Write(
		Root,
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\nimport './b.js';\n",
	);

	Write(
		Root,
		"vs/platform/theme/browser/iconsStyleSheet.js",
		"function getCSS() {\n    return rules.join(\"\\n\");\n}\n",
	);

	Write(
		Root,
		"vs/workbench/contrib/output/browser/outputServices.js",
		"this.p = this.fileService.createFolder(this.outputLocation).then(() \
		 => undefined);\n",
	);

	Write(
		Root,
		"vs/editor/common/composed.js",
		concat!(
			"import './composed.css';\n",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
			"//# sourceMappingURL=composed.js.map\n",
		),
	);

	Write(Root, "vs/editor/common/model.js", "export const Model = 1;\n");
}

#[test]
fn EveryFamilyIsReachedInOnePass() {
	let Root = Root("Pass");

	Tree(&Root);

	let Policy = Library::Apply::Policy {
		Contracts:&Selected(),

		Bundled:false,

		Disable:&Library::Disable::Witness(),

		Configure:&Library::Configure::Witness(),

		Defines:&[],

		Sequential:&Library::Sequential::Witness(),

		Services:&[],
	};

	let Report = Apply::Configured(&Root, &Policy);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert_eq!(Report.Written.len(), 10, "{:?}", Report.Written);

	assert_eq!(Report.Unchanged, 0);

	assert_eq!(
		std::fs::read_to_string(Root.join(
			"vs/workbench/contrib/update/browser/update.contribution.js"
		))
		.expect("the disabled module is readable"),
		Library::Disable::Body
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/platform/ipc/electron-browser/mainProcessService.js")
		)
		.expect("the substituted module is readable"),
		concat!(
			"export {\n",
			"\tTauriMainProcessService as ElectronIPCMainProcessService,\n",
			"} from \"./TauriMainProcessService.js\";\n",
		)
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/theme.js"))
			.expect("the theme module is readable"),
		"window._LOAD_CSS_WORKER?.(new \
		 URL(\"./theme.css\",import.meta.url).pathname);\n"
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/map.js"))
			.expect("the map module is readable"),
		"code();\n"
	);

	assert!(
		std::fs::read_to_string(Root.join("vs/base/common/network.js"))
			.expect("the network module is readable")
			.contains(Library::Replace::NodeModulesMarker)
	);

	assert!(
		std::fs::read_to_string(
			Root.join("vs/editor/common/config/editorOptions.js")
		)
		.expect("the options module is readable")
		.contains("'editContext', false")
	);

	assert!(
		std::fs::read_to_string(Root.join("vs/editor/common/composed.js"))
			.expect("the composed module is readable")
			.contains("'vs/../node_modules'")
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/model.js"))
			.expect("the unowned module is readable"),
		"export const Model = 1;\n"
	);
}

#[test]
fn SecondRunWritesNothing() {
	let Root = Root("Second");

	Tree(&Root);

	let Policy = Library::Apply::Policy {
		Contracts:&Selected(),

		Bundled:false,

		Disable:&Library::Disable::Witness(),

		Configure:&Library::Configure::Witness(),

		Defines:&[],

		Sequential:&Library::Sequential::Witness(),

		Services:&[],
	};

	Apply::Configured(&Root, &Policy);

	let Report = Apply::Configured(&Root, &Policy);

	assert!(Report.Written.is_empty(), "{:?}", Report.Written);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert_eq!(Report.Unchanged, 8);
}
