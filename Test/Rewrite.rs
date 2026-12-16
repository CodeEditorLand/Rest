//! # Test::Rewrite: the loader base URL is selected by its shape
//!
//! ## What this is
//!
//! `Rewrite::Fn` over the loader's `new URL(\`.../out/\`)` construction: the
//! rewrite, the marker, the second run, a different URL and a missing one.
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
	let Outcome =
		Rewrite::Fn(Source, Rewrite::Module).expect("the module parses");

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Marker));

	assert!(Text.contains(
		"const baseUrl = new URL(location.origin + \"/Static/Application/\");"
	));

	assert!(!Text.contains("vscode-file"));
}

#[test]
fn SecondRunIsAlreadyPresent() {
	let First = match Rewrite::Fn(Source, Rewrite::Module)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Fn(&First, Rewrite::Module).expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

#[test]
fn DifferentUrlIsAbsent() {
	let Other = Source.replace("/out/", "/dist/");

	assert_eq!(
		Rewrite::Fn(&Other, Rewrite::Module).expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn MissingConstructionIsAbsent() {
	assert_eq!(
		Rewrite::Fn("const a = 1;\n", Rewrite::Module)
			.expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn ParseErrorIsRefused() {
	assert!(Rewrite::Fn("const a = new URL(", Rewrite::Module).is_err());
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
		Rewrite::WorkerUrls(Worker, WorkerModule).expect("the module parses");

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::WorkerMarker));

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
		Rewrite::WorkerUrls(&Other, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

#[test]
fn SecondWorkerRunIsAlreadyPresent() {
	let First = match Rewrite::WorkerUrls(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::WorkerUrls(&First, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

#[test]
fn StylesheetChainFollowsTheJoin() {
	let Sheet = "function getCSS() {\n    return rules.join('\\n');\n}\n";

	let Outcome = Rewrite::IconsUrls(
		Sheet,
		"vs/platform/theme/browser/iconsStyleSheet.js",
	);

	let Text = match Outcome {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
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
	let Theme = "result.content = cssRules.join('\\n');\n";

	let Outcome = Rewrite::IconsUrls(
		Theme,
		"vs/workbench/services/themes/browser/fileIconThemeData.js",
	);

	match Outcome {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_FILE_ICON_THEME_URL_REWRITE_V2__"));

			assert!(Each.contains("cssRules.join('\\n')"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn UnrelatedModuleIsAbsent() {
	assert_eq!(
		Rewrite::IconsUrls("const a = 1;\n", "vs/editor/common/model.js"),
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

	match Rewrite::OutputFolder(Code) {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_OUTPUT_FOLDER_CATCH__"));

			assert!(Each.contains(".catch(() => undefined)"));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

#[test]
fn OutputFolderSecondRunIsAlreadyPresent() {
	let Code = ".then(() => undefined);\n";

	let First = match Rewrite::OutputFolder(Code) {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(Rewrite::OutputFolder(&First), Rewrite::Outcome::AlreadyPresent);
}

#[test]
fn OutputFolderAnchorAbsentIsReported() {
	assert_eq!(
		Rewrite::OutputFolder(".then(function () {});\n"),
		Rewrite::Outcome::Absent
	);
}

/// A different placement produces a different chain, with no code edit.
#[test]
fn ChainFollowsThePlacement() {
	let Placement = Rewrite::Placement {
		Application:"/App/",

		Extension:"/Ext/",

		Scheme:"vscode-file://vscode-app/",

		FileScheme:"file:///",
	};

	let Chain = Rewrite::IconChainFor(&Placement);

	// The chain escapes the separators, so the segments are matched unescaped.
	assert!(Chain.contains("App"), "{}", Chain);

	assert!(Chain.contains("Ext"), "{}", Chain);

	assert!(Chain.contains("out"), "{}", Chain);

	assert_eq!(
		Rewrite::IconChainFor(&Rewrite::Witness()),
		Rewrite::IconChain()
	);
}

/// The base URL follows the placement too.
#[test]
fn BaseUrlFollowsThePlacement() {
	let Placement = Rewrite::Placement {
		Application:"/App/",

		Extension:"/Ext/",

		Scheme:"vscode-file://vscode-app/",

		FileScheme:"file:///",
	};

	assert_eq!(
		Rewrite::ReplacementFor(&Placement),
		"new URL(location.origin + \"/App/\")"
	);
}
