//! # Test::Rewrite: the loader base URL is selected by its shape
//!
//! ## Contract
//!
//! - `BaseURLIsRewritten`: `Rewrite::Loader::Fn(<Source>, <Module>)` returns
//!   `Rewritten` text that starts with `Loader::Marker`, contains `new
//!   URL(location.origin + "/Static/Application/")` and no longer mentions
//!   `vscode-file`.
//! - `SecondRunIsAlreadyPresent`: re-running `Loader::Fn` on rewritten output
//!   returns `AlreadyPresent`.
//! - Refuses a construction whose last template chunk does not end in `/out/`
//!   and a missing construction as `Absent`, and a parse error as `Err`
//!   (mechanism: `Outcome`/`Result` assertions).
//! - `WorkerEntryBecomesAnAbsoluteURL`, `NonWorkerURLIsAbsent` and
//!   `SecondWorkerRunIsAlreadyPresent`: `Rewrite::Worker::Fn(<Text>, <Module>)`
//!   rewrites a worker entry to `/Static/Application/<resolved>`, leaves a
//!   non-worker URL alone and is idempotent;
//!   `WorkerEntryInStagingTreeGetsTreeRelativeURL` and
//!   `StaticTemplateWorkerEntryBecomesAnAbsoluteURL` cover the staging root
//!   strip and a static template literal.
//! - `StylesheetChainFollowsTheJoin`, `IconThemeChainFollowsItsJoin` and
//!   `UnrelatedModuleIsAbsent`: `Rewrite::Icon::Fn` appends the marker and
//!   chain to the `iconsStyleSheet.js` and `fileIconThemeData.js` joins, and
//!   returns `Absent` for an unowned module.
//! - `ChainFollowsThePlacement` and `BaseURLFollowsThePlacement`:
//!   `Icon::ChainFor` and `Loader::ReplacementFor` follow the supplied
//!   `Placement`, and `Witness()` equals `Chain()`.
//! - `OutputFolderRejectionIsCaught` and its siblings:
//!   `Rewrite::OutputFolder::Fn` appends `.catch(() => undefined)` with the
//!   marker, returns `AlreadyPresent` on a second run and `Absent` for another
//!   `.then` anchor.
//! - `CheckpointMarksWrapEveryAnchorOnce`, `BootMarksAndBackfillAreInserted`
//!   and `EnablementProgramLandsInBothMethods`: `Rewrite::Program::Fn` places
//!   each program set, returns `AlreadyPresent` on a second run, and reports
//!   `Absent(<shape>)` or `Ambiguous(<shape>, <Count>)` for a missing or
//!   repeated anchor.
//! - `HostInvokeResolvesThroughTheBridgeHost`: the boot invoke placeholder
//!   resolves to `globalThis.__LAND_HOST__?.Invoke` and never hardcodes a
//!   Tauri global.
//! - `DragProgramStampsTitlebarOnce` and `DragSetOwnsBothTitlebarParts`:
//!   `Rewrite::Program::Drag` prepends the Tauri drag-region stamp to a
//!   titlebar module, returns `AlreadyPresent` on a second run, and
//!   `Rewrite::Program::Apply` owns both titlebar-part module suffixes and no
//!   other module.
//! - `MUST` compare the whole rewritten URL expression, not a shape (mechanism:
//!   exact `contains`/`starts_with` assertions).
//!
//! ## Limits
//!
//! - Tests only the fixture shapes in this file; other upstream modules and
//!   other `Rewrite` paths are not exercised.
//! - The icon and output-folder rewrites match exact emitted text, so the suite
//!   proves the anchor text, not a general parser.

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

use LibraryRest::Rewrite;

/// The construction as `workbench.js` emits it.
const Source:&str = concat!(
	"const baseUrl = new URL(\n",
	"    `${fileUriFromPath(configuration2.appRoot, { scheme: \"vscode-file\" \
	 })}/out/`\n",
	");\n",
);

/// The loader base URL is rewritten to the application origin with the marker.
#[test]
fn BaseURLIsRewritten() {
	let Text = match Rewrite::Loader::Fn(Source, Rewrite::Loader::Module)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Loader::Marker));

	assert!(Text.contains(
		"const baseUrl = new URL(location.origin + \"/Static/Application/\");"
	));

	assert!(!Text.contains("vscode-file"));
}

/// A second rewrite of the loader reports `AlreadyPresent`.
#[test]
fn SecondRunIsAlreadyPresent() {
	assert_eq!(
		Rewrite::Loader::Fn(
			&(match Rewrite::Loader::Fn(Source, Rewrite::Loader::Module)
				.expect("the module parses")
			{
				Rewrite::Outcome::Rewritten(Each) => Each,

				Other => {
					Compositional::Panicked!(
						"expected a rewrite, got {:?}",
						Other
					);
				},
			}),
			Rewrite::Loader::Module
		)
		.expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

/// A loader URL whose last template chunk ends in `/dist/` is `Absent`.
#[test]
fn DifferentURLIsAbsent() {
	assert_eq!(
		Rewrite::Loader::Fn(
			&Source.replace("/out/", "/dist/"),
			Rewrite::Loader::Module
		)
		.expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

/// A module with no loader construction is `Absent`.
#[test]
fn MissingConstructionIsAbsent() {
	assert_eq!(
		Rewrite::Loader::Fn("const a = 1;\n", Rewrite::Loader::Module)
			.expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

/// A module that does not parse is refused as `Err`.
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

/// A worker entry becomes an absolute URL under `/Static/Application/`.
#[test]
fn WorkerEntryBecomesAnAbsoluteURL() {
	let Text = match Rewrite::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Worker::Marker));

	assert!(Text.contains(concat!(
		"new URL(\"/Static/Application/vs/workbench/services/extensions/\
		 browser/",
		"extensionHostWorkerMain.js\", location.origin)",
	)));
}

/// A relative URL that names no worker entry is `Absent`.
#[test]
fn NonWorkerURLIsAbsent() {
	let Other =
		Worker.replace("extensionHostWorkerMain.ts?esm", "someModule.js");

	assert_eq!(
		Rewrite::Worker::Fn(&Other, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::Absent
	);
}

/// A second worker rewrite reports `AlreadyPresent`.
#[test]
fn SecondWorkerRunIsAlreadyPresent() {
	let First = match Rewrite::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Worker::Fn(&First, WorkerModule).expect("the module parses"),
		Rewrite::Outcome::AlreadyPresent
	);
}

/// A staging-tree path is stripped at the tree root, not left in the URL.
#[test]
fn WorkerEntryInStagingTreeGetsTreeRelativeURL() {
	let Text =
		match Rewrite::Worker::Fn("const W = new URL(\"../../../api/worker/extensionHostWorkerMain.ts?esm\", import.meta.url);\n", "/Volumes/Land/Element/Rest/Target/Microsoft/VSCode.staging/out/vs/workbench/services/extensions/browser/webWorkerExtensionHost.js").expect("the module parses") {
			Rewrite::Outcome::Rewritten(Each) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

	assert!(Text.contains(
		"\"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js\""
	));

	assert!(!Text.contains("VSCode.staging"));
}

/// A static template-literal URL naming a worker entry is rewritten too.
#[test]
fn StaticTemplateWorkerEntryBecomesAnAbsoluteURL() {
	let Text =
		match Rewrite::Worker::Fn("const W = new URL(`../worker/webWorkerExtensionHostIframe.html`, import.meta.url);\n", "vs/workbench/services/extensions/browser/webWorkerExtensionHost.js").expect("the module parses") {
			Rewrite::Outcome::Rewritten(Each) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

	assert!(Text.contains(concat!(
		"\"/Static/Application/vs/workbench/services/extensions/worker/",
		"webWorkerExtensionHostIframe.html\""
	)));

	assert!(Text.contains("location.origin"));
}

/// The stylesheet join expression receives the marker and URL chain.
#[test]
fn StylesheetChainFollowsTheJoin() {
	let Text = match Rewrite::Icon::Fn(
		"function getCSS() {\n    return rules.join(\"\\n\");\n}\n",
		"vs/platform/theme/browser/iconsStyleSheet.js",
	) {
		Rewrite::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.contains("__LAND_ICONS_STYLESHEET_URL_REWRITE_V2__"));

	assert!(Text.contains(
		".replace(/vscode-file:\\/\\/vscode-app\\/Static\\/Application\\/out\\\
		 //g,"
	));
}

/// The file-icon-theme join expression receives the marker and keeps its join.
#[test]
fn IconThemeChainFollowsItsJoin() {
	match Rewrite::Icon::Fn(
		"result.content = cssRules.join(\"\\n\");\n",
		"vs/workbench/services/themes/browser/fileIconThemeData.js",
	) {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_FILE_ICON_THEME_URL_REWRITE_V2__"));

			assert!(Each.contains("cssRules.join(\"\\n\")"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// An unowned module is `Absent`.
#[test]
fn UnrelatedModuleIsAbsent() {
	assert_eq!(
		Rewrite::Icon::Fn("const a = 1;\n", "vs/editor/common/model.js"),
		Rewrite::Outcome::Absent
	);
}

/// The output-folder promise chain gains `.catch(() => undefined)` and the
/// marker.
#[test]
fn OutputFolderRejectionIsCaught() {
	match Rewrite::OutputFolder::Fn(concat!(
		"this.outputFolderCreationPromise = this.fileService.createFolder(\n",
		"    this.outputLocation,\n",
		").then(() => undefined);\n",
	)) {
		Rewrite::Outcome::Rewritten(Each) => {
			assert!(Each.contains("__LAND_OUTPUT_FOLDER_CATCH__"));

			assert!(Each.contains(".catch(() => undefined)"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

/// A second output-folder rewrite reports `AlreadyPresent`.
#[test]
fn OutputFolderSecondRunIsAlreadyPresent() {
	assert_eq!(
		Rewrite::OutputFolder::Fn(
			&(match Rewrite::OutputFolder::Fn(".then(() => undefined);\n") {
				Rewrite::Outcome::Rewritten(Each) => Each,

				Other => {
					Compositional::Panicked!(
						"expected a rewrite, got {:?}",
						Other
					);
				},
			})
		),
		Rewrite::Outcome::AlreadyPresent
	);
}

/// A promise chain with another `.then` anchor is `Absent`.
#[test]
fn OutputFolderAnchorAbsentIsReported() {
	assert_eq!(
		Rewrite::OutputFolder::Fn(".then(function () {});\n"),
		Rewrite::Outcome::Absent
	);
}

/// The chain follows a supplied placement and `Witness()` matches `Chain()`.
#[test]
fn ChainFollowsThePlacement() {
	let Chain = Rewrite::Icon::ChainFor(&Rewrite::Placement {
		Application:"/App/",

		Extension:"/Ext/",

		FileScheme:"file:///",

		Scheme:"vscode-file://vscode-app/",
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

/// The loader replacement follows the supplied placement's application path.
#[test]
fn BaseURLFollowsThePlacement() {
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

/// Each checkpoint anchor receives its marker once and a second run is
/// `AlreadyPresent`.
#[test]
fn CheckpointMarksWrapEveryAnchorOnce() {
	let Out = match Rewrite::Program::Fn(
		concat!(
			"const a = new \
			 ElectronIPCMainProcessService(this.configuration.windowId);\n",
			"const b = new \
			 NativeWorkbenchEnvironmentService(this.configuration, \
			 productService);\n",
			"const c = new SharedProcessService(this.configuration.windowId, \
			 logService);\n",
			"const d = new FileService(logService);\n",
			"const [{ configurationService, agentsModeService }, \
			 storageService] = await Promise.all([]);\n",
			"const workbench = new Workbench();\n",
		),
		Rewrite::Program::Checkpoint_Marker,
		Rewrite::Program::Checkpoint(),
	) {
		Rewrite::Program::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:desktop:CP1:MainProcessService"));

	assert!(Out.contains("land:desktop:CP6:Workbench"));

	assert_eq!(
		Rewrite::Program::Fn(
			&Out,
			Rewrite::Program::Checkpoint_Marker,
			Rewrite::Program::Checkpoint()
		),
		Rewrite::Program::Outcome::AlreadyPresent
	);
}

/// A missing checkpoint anchor is reported as `Absent` with its shape.
#[test]
fn CheckpointAnchorAbsentIsReported() {
	assert_eq!(
		Rewrite::Program::Fn(
			"const a = new \
			 ElectronIPCMainProcessService(this.configuration.windowId);\n",
			Rewrite::Program::Checkpoint_Marker,
			Rewrite::Program::Checkpoint()
		),
		Rewrite::Program::Outcome::Absent(
			"new NativeWorkbenchEnvironmentService(...)".to_string()
		)
	);
}

/// A repeated checkpoint anchor is reported as `Ambiguous` with its shape and
/// count.
#[test]
fn CheckpointAmbiguousAnchorIsReported() {
	assert_eq!(
		Rewrite::Program::Fn(
			concat!(
				"const a = new \
				 ElectronIPCMainProcessService(this.configuration.windowId);\n",
				"const b = new \
				 NativeWorkbenchEnvironmentService(this.configuration, \
				 productService);\n",
				"const c = new \
				 SharedProcessService(this.configuration.windowId, \
				 logService);\n",
				"const d = new FileService(logService);\n",
				"const e = new FileService(logService);\n",
				"const [{ configurationService, agentsModeService }, \
				 storageService] = await Promise.all([]);\n",
				"const workbench = new Workbench();\n",
			),
			Rewrite::Program::Checkpoint_Marker,
			Rewrite::Program::Checkpoint()
		),
		Rewrite::Program::Outcome::Ambiguous(
			"new FileService(...)".to_string(),
			2
		)
	);
}

/// The boot marks and configuration backfill are inserted and a second run is
/// `AlreadyPresent`.
#[test]
fn BootMarksAndBackfillAreInserted() {
	let Out = match Rewrite::Program::Fn(
		concat!(
			"async function load() {\n",
			"const configuration = await resolveWindowConfiguration();\n",
			"setupNLS(configuration);\n",
			"const result = await import(workbenchUrl);\n",
			"result.main(configuration);\n",
			"}\n",
		),
		Rewrite::Program::Boot_Marker,
		Rewrite::Program::Boot(),
	) {
		Rewrite::Program::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:error:rejection:"));

	assert!(Out.contains("land:wb:resolveConfig"));

	assert!(Out.contains("configuration.backupPath"));

	assert!(
		Out.contains("configuration.backupPath !== void 0")
			|| Out.contains("configuration.backupPath !== undefined"),
		"backupPath backfill must leave undefined untouched (esbuild lowers `!== undefined` to `!== void 0`)"
	);

	assert!(Out.contains("await result.main(configuration);"));

	assert!(Out.contains("land:wb:main"));

	assert!(
		Out.contains("__LAND_HOST__"),
		"the boot invoke resolves through the bridge-installed host seam"
	);

	assert!(
		!Out.contains("__TAURI_INTERNALS__"),
		"the boot invoke is not a hardcoded Tauri probe"
	);

	assert_eq!(
		Rewrite::Program::Fn(
			&Out,
			Rewrite::Program::Boot_Marker,
			Rewrite::Program::Boot()
		),
		Rewrite::Program::Outcome::AlreadyPresent
	);
}

/// The host invoke placeholder resolves to the bridge-installed host seam, not
/// a hardcoded Tauri global.
#[test]
fn HostInvokeResolvesThroughTheBridgeHost() {
	let Expr = Rewrite::Program::Host_Invoke_Expression();

	assert!(
		Expr.contains("__LAND_HOST__"),
		"the host invoke expression names the bridge host: {Expr}"
	);

	assert!(
		!Expr.contains("__TAURI"),
		"the host invoke expression must not hardcode a Tauri global: {Expr}"
	);

	let Out = Rewrite::Program::Render_Program(
		"const HostInvoke = () => __LAND_HOST_INVOKE__;",
		"",
		&[],
	);

	assert!(Out.contains("__LAND_HOST__"));

	assert!(!Out.contains("__LAND_HOST_INVOKE__"));
}

/// A missing boot anchor is reported as `Absent` with its shape.
#[test]
fn BootAnchorAbsentIsReported() {
	assert_eq!(
		Rewrite::Program::Fn(
			"result.main(configuration);\n",
			Rewrite::Program::Boot_Marker,
			Rewrite::Program::Boot()
		),
		Rewrite::Program::Outcome::Absent(
			"const configuration = await resolveWindowConfiguration(...)"
				.to_string()
		)
	);
}

/// The enablement program lands in both `store` and `remove` methods and a
/// second run is `AlreadyPresent`.
#[test]
fn EnablementProgramLandsInBothMethods() {
	let Out = match Rewrite::Program::Fn(
		concat!(
			"export class AbstractStorageService extends Disposable {\n",
			"	store(key, value, scope, target, external = false) {\n",
			"		return Promise.resolve();\n",
			"	}\n",
			"	remove(key, scope, external = false) {\n",
			"		return Promise.resolve();\n",
			"	}\n",
			"	get(key, scope, fallbackValue) {\n",
			"		return this.getStorage(scope)?.get(key, fallbackValue);\n",
			"	}\n",
			"	getBoolean(key, scope, fallbackValue) {\n",
			"		return this.getStorage(scope)?.getBoolean(key, fallbackValue);\n",
			"	}\n",
			"	getNumber(key, scope, fallbackValue) {\n",
			"		return this.getStorage(scope)?.getNumber(key, fallbackValue);\n",
			"	}\n",
			"	getObject(key, scope, fallbackValue) {\n",
			"		return this.getStorage(scope)?.getObject(key, fallbackValue);\n",
			"	}\n",
			"}\n",
		),
		Rewrite::Program::Enablement_Marker,
		Rewrite::Program::Enablement(),
	) {
		Rewrite::Program::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(Out.matches("extensions:setDisabled").count(), 2);

	assert_eq!(
		Rewrite::Program::Fn(
			&Out,
			Rewrite::Program::Enablement_Marker,
			Rewrite::Program::Enablement()
		),
		Rewrite::Program::Outcome::AlreadyPresent
	);
}

/// A missing enablement method is reported as `Absent` with its shape.
#[test]
fn EnablementMethodAbsentIsReported() {
	assert_eq!(
		Rewrite::Program::Fn(
			"export class A {\n	store(key, value) {\n	}\n}\n",
			Rewrite::Program::Enablement_Marker,
			Rewrite::Program::Enablement()
		),
		Rewrite::Program::Outcome::Absent("the method remove(...)".to_string())
	);
}

/// The drag-region program is prepended to a titlebar module once, stamps the
/// Tauri attribute and marks the module with its marker.
#[test]
fn DragProgramStampsTitlebarOnce() {
	let Out = match Rewrite::Program::Fn(
		concat!(
			"export class TitlebarPart {\n",
			"	createContentArea(parent) {\n",
			"		this.dragRegion = prepend(this.rootContainer, 	$(\"div.titlebar-drag-region\"));\n",
			"	}\n",
			"}\n",
		),
		Rewrite::Program::Drag_Marker,
		Rewrite::Program::Drag(),
	) {
		Rewrite::Program::Outcome::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.starts_with("if (!globalThis"));
	assert!(Out.contains("data-tauri-drag-region"));
	assert!(Out.contains("land:titlebar:drag"));
	assert!(Out.contains("MutationObserver"));
	assert!(Out.contains("export class TitlebarPart"));

	assert_eq!(
		Rewrite::Program::Fn(
			&Out,
			Rewrite::Program::Drag_Marker,
			Rewrite::Program::Drag()
		),
		Rewrite::Program::Outcome::AlreadyPresent
	);
}

/// `Apply` owns both titlebar-part module suffixes and no other module.
#[test]
fn DragSetOwnsBothTitlebarParts() {
	let Module = "export class TitlebarPart {\n}\n";

	for Path in [
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",
		"vs/sessions/browser/parts/titlebarPart.js",
	] {
		match Rewrite::Program::Apply(Path, Module, None)
			.expect("the titlebar part is owned")
		{
			Rewrite::Program::Effect::Rewritten(Each) => {
				assert!(Each.contains("data-tauri-drag-region"));
			},

			Other => {
				Compositional::Panicked!(
					"expected a rewrite for {Path}, got {:?}",
					Other
				);
			},
		}
	}

	assert_eq!(
		Rewrite::Program::Apply(
			"vs/workbench/browser/parts/editor/editorPart.js",
			Module,
			None
		),
		None
	);
}

/// The drag set renders the extracted selector lists into the payload.
#[test]
fn DragPayloadRendersTheExtractedSelectors() {
	match Rewrite::Program::Apply(
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",
		"export class TitlebarPart {\n}\n",
		Some(&Rewrite::Drag::Selectors {
			Drag:vec![".part.titlebar > .titlebar-drag-region".to_string()],

			NoDrag:vec![".menubar-menu-button".to_string()],
		}),
	)
	.expect("the titlebar part is owned")
	{
		Rewrite::Program::Effect::Rewritten(Each) => {
			assert!(Each.contains(".part.titlebar > .titlebar-drag-region"));

			assert!(Each.contains(".menubar-menu-button"));

			assert!(!Each.contains("__LAND_DRAG_SELECTORS__"));

			assert!(!Each.contains("__LAND_NO_DRAG_SELECTORS__"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}
