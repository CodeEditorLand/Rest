//! # Test::Rewrite: the loader base URL is selected by its shape
//!
//! ## What this is
//!
//! `Rewrite::Loader::Fn` over the loader's `new URL(\`.../out/\`)`
//! construction: the rewrite, the marker, the second run, a different URL and a
//! missing one.
//!
//! ## Why it exists
//!
//! The transform this replaces matched the emitted text of a template literal
//! containing a call, so a reformat skipped it and the loader kept resolving
//! through a scheme the product does not serve. `DifferentUrlIsAbsent` is the
//! boundary: only a construction whose last chunk ends in `/out/` is the one.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the rewritten statement is compared whole.
//! - A missing construction that is silently left alone: it must be `Absent`.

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

use Library::Rewrite;

/// The construction as `workbench.js` emits it.
const Source:&str = concat!(
	"const baseUrl = new URL(\n",
	"    `${fileUriFromPath(configuration2.appRoot, { scheme: \"vscode-file\" \
	 })}/out/`\n",
	");\n",
);

#[test]
fn BaseUrlIsRewritten() {
	let Outcome = Rewrite::Loader::Fn(Source, Rewrite::Loader::Module)
		.expect("the module parses");

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Loader::Marker));

	assert!(Text.contains(
		"const baseUrl = new URL(location.origin + \"/Static/Application/\");"
	));

	assert!(!Text.contains("vscode-file"));
}

#[test]
fn SecondRunIsAlreadyPresent() {
	let First = match Rewrite::Loader::Fn(Source, Rewrite::Loader::Module)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Loader::Fn(&First, Rewrite::Loader::Module)
			.expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

#[test]
fn DifferentUrlIsAbsent() {
	let Other = Source.replace("/out/", "/dist/");

	assert_eq!(
		Rewrite::Loader::Fn(&Other, Rewrite::Loader::Module)
			.expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn MissingConstructionIsAbsent() {
	assert_eq!(
		Rewrite::Loader::Fn("const a = 1;\n", Rewrite::Loader::Module)
			.expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn ParseErrorIsRefused() {
	assert!(
		Rewrite::Loader::Fn("const a = new URL(", Rewrite::Loader::Module)
			.is_err()
	);
}

/// A module that names a worker entry relative to itself.
const Worker:&str = concat!(
	"const Worker = new URL(\"./extensionHostWorkerMain.ts?esm\", \
	 import.meta.url);\n",
);

/// The module's path inside the tree.
const WorkerModule:&str =
	"vs/workbench/services/extensions/browser/extensionHostService.js";

#[test]
fn WorkerEntryBecomesAnAbsoluteUrl() {
	let Outcome =
		Rewrite::Worker::Fn(Worker, WorkerModule).expect("the module parses");

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Worker::Marker));

	assert!(Text.contains(concat!(
		"new URL(\"/Static/Application/vs/workbench/services/extensions/\
		 browser/",
		"extensionHostWorkerMain.js\", location.origin)",
	)));
}

#[test]
fn NonWorkerUrlIsAbsent() {
	let Other =
		Worker.replace("extensionHostWorkerMain.ts?esm", "someModule.js");

	assert_eq!(
		Rewrite::Worker::Fn(&Other, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn SecondWorkerRunIsAlreadyPresent() {
	let First = match Rewrite::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Worker::Fn(&First, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

#[test]
fn StylesheetChainFollowsTheJoin() {
	let Outcome = Rewrite::Icon::Fn(
		"function getCSS() {\n    return rules.join(\"\\n\");\n}\n",
		"vs/platform/theme/browser/iconsStyleSheet.js",
	);

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.contains("__LAND_ICONS_STYLESHEET_URL_REWRITE_V2__"));

	assert!(Text.contains(
		".replace(/vscode-file:\\/\\/vscode-app\\/Static\\/Application\\/out\\\
		 //g,"
	));
}

#[test]
fn IconThemeChainFollowsItsJoin() {
	let Outcome = Rewrite::Icon::Fn(
		"result.content = cssRules.join(\"\\n\");\n",
		"vs/workbench/services/themes/browser/fileIconThemeData.js",
	);

	match Outcome {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_FILE_ICON_THEME_URL_REWRITE_V2__"));

			assert!(Each.contains("cssRules.join(\"\\n\")"));
		},

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn UnrelatedModuleIsAbsent() {
	assert_eq!(
		Rewrite::Icon::Fn("const a = 1;\n", "vs/editor/common/model.js"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn OutputFolderRejectionIsCaught() {
	let Code = concat!(
		"this.outputFolderCreationPromise = this.fileService.createFolder(\n",
		"    this.outputLocation,\n",
		").then(() => undefined);\n",
	);

	match Rewrite::OutputFolder::Fn(Code) {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_OUTPUT_FOLDER_CATCH__"));

			assert!(Each.contains(".catch(() => undefined)"));
		},

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn OutputFolderSecondRunIsAlreadyPresent() {
	let First = match Rewrite::OutputFolder::Fn(".then(() => undefined);\n") {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::OutputFolder::Fn(&First),
		Rewrite::Outcome::AlreadyPresent
	);
}

#[test]
fn OutputFolderAnchorAbsentIsReported() {
	assert_eq!(
		Rewrite::OutputFolder::Fn(".then(function () {});\n"),
		Rewrite::Outcome::Absent
	);
}

/// A different placement produces a different chain, with no code edit.
#[test]
fn ChainFollowsThePlacement() {
	let Chain = Rewrite::Icon::ChainFor(&Rewrite::Placement {
		Application:"/App/",

		Extension:"/Ext/",

		Scheme:"vscode-file://vscode-app/",

		FileScheme:"file:///",
	});

	// The chain escapes the separators, so the segments are matched unescaped.
	assert!(Chain.contains("App"), "{}", Chain);

	assert!(Chain.contains("Ext"), "{}", Chain);

	assert!(Chain.contains("out"), "{}", Chain);

	assert_eq!(
		Rewrite::Icon::ChainFor(&Rewrite::Witness()),
		Rewrite::Icon::Chain()
	);
}

/// The base URL follows the placement too.
#[test]
fn BaseUrlFollowsThePlacement() {
	assert_eq!(
		Rewrite::Loader::ReplacementFor(&Rewrite::Placement {
			Application:"/App/",

			Extension:"/Ext/",

			Scheme:"vscode-file://vscode-app/",

			FileScheme:"file:///",
		}),
		"new URL(location.origin + \"/App/\")"
	);
}

#[test]
fn CheckpointMarksWrapEveryAnchorOnce() {
	let Text = concat!(
		"const a = new ElectronIPCMainProcessService(this.configuration.windowId);\n",
		"const b = new NativeWorkbenchEnvironmentService(this.configuration, productService);\n",
		"const c = new SharedProcessService(this.configuration.windowId, logService);\n",
		"const d = new FileService(logService);\n",
		"const [{ configurationService, agentsModeService }, storageService] = await Promise.all([\n",
		"const workbench = new Workbench(\n",
	);

	let Set = Rewrite::Payload::Checkpoint().expect("the checkpoint payload reads");

	let Out = match Rewrite::Marks::Fn(Text, Set) {
		Rewrite::Marks::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:desktop:CP1:MainProcessService"));

	assert!(Out.contains("land:desktop:CP6:Workbench"));

	assert_eq!(
		Rewrite::Marks::Fn(&Out, Set),
		Rewrite::Marks::Outcome::AlreadyPresent
	);
}

#[test]
fn CheckpointAnchorAbsentIsReported() {
	let Text =
		"const a = new ElectronIPCMainProcessService(this.configuration.windowId);\n";

	let Set = Rewrite::Payload::Checkpoint().expect("the checkpoint payload reads");

	assert_eq!(
		Rewrite::Marks::Fn(Text, Set),
		Rewrite::Marks::Outcome::Absent(
			"new NativeWorkbenchEnvironmentService(this.configuration, productService)"
				.to_string()
		)
	);
}

#[test]
fn CheckpointAmbiguousAnchorIsReported() {
	let Text = concat!(
		"new ElectronIPCMainProcessService(this.configuration.windowId)\n",
		"new NativeWorkbenchEnvironmentService(this.configuration, productService)\n",
		"new SharedProcessService(this.configuration.windowId, logService)\n",
		"new FileService(logService)\nnew FileService(logService)\n",
		"const [{ configurationService, agentsModeService }, storageService] = await Promise.all([\n",
		"const workbench = new Workbench(\n",
	);

	let Set = Rewrite::Payload::Checkpoint().expect("the checkpoint payload reads");

	assert_eq!(
		Rewrite::Marks::Fn(Text, Set),
		Rewrite::Marks::Outcome::Ambiguous(
			"new FileService(logService)".to_string(),
			2
		)
	);
}

#[test]
fn BootMarksAndBackfillAreInserted() {
	let Text = concat!(
		"const configuration = await resolveWindowConfiguration();\n",
		"setupNLS(configuration);\n",
		"const result = await import(workbenchUrl);\n",
		"result.main(configuration);\n",
	);

	let Set = Rewrite::Payload::Boot().expect("the boot payload reads");

	let Out = match Rewrite::Marks::Fn(Text, Set) {
		Rewrite::Marks::Outcome::Rewritten(Each) => Each,

		Other => {
			Backplane::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:error:rejection:"));

	assert!(Out.contains(
		"performance.mark(\"land:wb:resolveConfig\");const configuration = await resolveWindowConfiguration();"
	));

	assert!(Out.contains("configuration.backupPath"));

	assert!(Out.contains("await result.main(configuration);"));

	assert!(Out.contains("land:wb:main"));

	assert_eq!(
		Rewrite::Marks::Fn(&Out, Set),
		Rewrite::Marks::Outcome::AlreadyPresent
	);
}

#[test]
fn BootAnchorAbsentIsReported() {
	let Set = Rewrite::Payload::Boot().expect("the boot payload reads");

	assert_eq!(
		Rewrite::Marks::Fn("result.main(configuration);\n", Set),
		Rewrite::Marks::Outcome::Absent(
			"const configuration = await resolveWindowConfiguration();"
				.to_string()
		)
	);
}
