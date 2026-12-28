//! # Exclude::Family: the declared exclusion families, as data
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Exclusion>`: the fourteen declared exclusion families
//!   (`Electron`, `Node`, `NLS`, `Potential`, `Server`, `Standalone`,
//!   `Telemetry`, `Test`, `Workbench`, `BuiltIn`, `Bootstrap`, `Types`,
//!   `ChromiumIPC`, `Network`), each with its matcher `Kind` and `Patterns`,
//!   transcribed from Output's `ESBuild/Exclude/*.ts`.
//! - The upstream browser worker extension host (`vs/workbench/api/worker/*`,
//!   `vs/workbench/services/extensions/worker/*` and
//!   `vs/workbench/services/extensions/browser/webWorkerExtensionHost.js`) is
//!   product code: Browser/Static, WebWorker and GroveWASM profiles all ship
//!   and load it. It has no exclusion family; a family that named those modules
//!   would contradict the shipped tree if staging ever applied the path
//!   families.
//! - `MUST` keep the family list as the single source: `Exclude::Path` and
//!   `Exclude::Content` read only this list (mechanism: `Family::Fn`).
//!
//! ## Limits
//!
//! - This module only supplies data; it does not match paths or content.
//! - The `BuiltIn` set is a product choice, not a mechanical rule.
//!
//! Because: the patterns are the decision; keeping them as data lets a product
//! select a closure and keeps the matcher free of the list it matches against.

/// Every family, in the order the files are listed.
pub fn Fn() -> Vec<Exclusion> {

	vec![
		Exclusion {
			Identity:"Electron",

			Kind:Kind::Path,

			Patterns:&[
				"/base/parts/contextmenu/electron-main/*",

				"/base/parts/contextmenu/electron-browser/*",

				"/base/parts/ipc/electron-main/*",

				"/base/parts/ipc/electron-browser/*",

				"/base/parts/sandbox/electron-browser/*",

				"/code/electron-*",

				"/platform/**/electron-*",

				"/platform/webContentExtractor/test/electron-main/*",

				"/workbench/contrib/chat/electron-browser/*",

				"/workbench/contrib/codeEditor/electron-browser/*",

				"/workbench/contrib/debug/electron-browser/*",

				"/workbench/contrib/emergencyAlert/electron-browser/*",

				"/workbench/contrib/encryption/electron-browser/*",

				"/workbench/contrib/extensions/electron-browser/*",

				"/workbench/contrib/externalTerminal/electron-browser/*",

				"/workbench/contrib/files/electron-browser/*",

				"/workbench/contrib/inlineChat/electron-browser/*",

				"/workbench/contrib/issue/electron-browser/*",

				"/workbench/contrib/localHistory/electron-browser/*",

				"/workbench/contrib/localization/electron-browser/*",

				"/workbench/contrib/logs/electron-browser/*",

				"/workbench/contrib/mcp/electron-browser/*",

				"/workbench/contrib/mergeEditor/electron-browser/*",

				"/workbench/contrib/performance/electron-browser/*",

				"/workbench/contrib/remote/electron-browser/*",

				"/workbench/contrib/remoteTunnel/electron-browser/*",

				"/workbench/contrib/splash/electron-browser/*",

				"/workbench/contrib/tags/electron-browser/*",

				"/workbench/contrib/tasks/electron-browser/*",

				"/workbench/contrib/terminal/electron-browser/*",

				"/workbench/contrib/userDataSync/electron-browser/*",

				"/workbench/contrib/webview/electron-browser/*",

				"/workbench/electron-*",

				"/workbench/services/**/electron-*",

				"/base/parts/ipc/common/ipc.electron.js",

				"/base/parts/ipc/electron-main/ipc.electron.js",

				"/base/parts/ipc/electron-browser/ipc.electron.js",

				"/base/parts/sandbox/common/electronTypes.js",

				"/base/parts/sandbox/electron-browser/electronTypes.js",

				"/platform/menubar/common/menubar.js",

				"/platform/remote/common/electronRemoteResources.js",

				"/platform/download/common/*",

				"/platform/update/common/*",

				"/workbench/browser/parts/titlebar/*",

				"/workbench/contrib/relauncher/browser/*",

				"/workbench/contrib/update/browser/*",

				"/workbench/services/driver/*",

				"/workbench/services/host/browser/browserHostService.js",

				"/workbench/services/title/browser/titleService.js",
			],
		},

		Exclusion {
			Identity:"Node",

			Kind:Kind::Path,

			Patterns:&[
				"/base/node/*",

				"/base/parts/ipc/node/*",

				"/base/parts/sandbox/node/*",

				"/base/parts/storage/node/*",

				"/platform/backup/node/*",

				"/platform/checksum/node/*",

				"/platform/diagnostics/node/*",

				"/platform/environment/node/*",

				"/platform/extensionManagement/node/*",

				"/platform/externalTerminal/node/*",

				"/platform/files/node/*",

				"/platform/files/node/watcher",

				"/platform/languagePacks/node/*",

				"/platform/lifecycle/node/*",

				"/platform/log/node/*",

				"/platform/mcp/node/*",

				"electron-main/",

				"node/",

				"common/",

				"desktop.contribution",

				"vs/platform/native/common/native.js",

				"/platform/native/*",

				"/platform/native/electron-main/*",

				"/platform/native/node/*",

				"/platform/policy/node/*",

				"/platform/remote/node/*",

				"/platform/remoteTunnel/node/*",

				"/platform/request/node/*",

				"/platform/sharedProcess/*",

				"/platform/shell/node/*",

				"/platform/sign/node/*",

				"/platform/state/node/*",

				"/platform/telemetry/node/*",

				"/platform/terminal/node/*",

				"/platform/tunnel/node/*",

				"/platform/update/node/*",

				"/platform/userDataProfile/node/*",

				"/platform/userDataSync/node/*",

				"/platform/webContentExtractor/node/*",

				"/platform/windows/node/*",

				"/platform/workspaces/node/*",

				"/workbench/api/node/*",

				"/workbench/contrib/debug/node/*",

				"/workbench/contrib/externalTerminal/node/*",

				"/workbench/contrib/terminal/node/*",

				"/workbench/services/integrity/node/*",

				"/workbench/services/search/node/*",

				"/base/parts/ipc/common/ipc.net.js",

				"/workbench/services/extensions/browser/\
				 extensionsScannerService.js",
			],
		},

		Exclusion {
			Identity:"NLS",

			Kind:Kind::Path,

			Patterns:&["nls.metadata.json", "/**/nls.metadata.json"],
		},

		Exclusion {
			Identity:"Potential",

			Kind:Kind::Path,

			Patterns:&[
				"/platform/profiling/*",

				"/platform/cssDev/*",

				"/base/common/marked",

				"/base/browser/dompurify",
			],
		},

		Exclusion {
			Identity:"Server",

			Kind:Kind::Path,

			Patterns:&["/server/"],
		},

		Exclusion {
			Identity:"Standalone",

			Kind:Kind::Path,

			Patterns:&[
				"/editor/standalone/*",

				"/editor/editor.main.js",

				"/editor/contrib/snippet/browser/snippet.md",
			],
		},

		Exclusion {
			Identity:"Telemetry",

			Kind:Kind::Path,

			Patterns:&[
				"/platform/telemetry/*",

				"/workbench/contrib/bracketPairColorizer2Telemetry/*",

				"/workbench/contrib/telemetry/*",

				"/workbench/services/telemetry/*",

				"/platform/telemetry/browser/errorTelemetry.js",

				"/platform/telemetry/common/errorTelemetry.js",

				"/platform/telemetry/common/remoteTelemetryChannel.js",

				"/platform/telemetry/common/serverTelemetryService.js",

				"/platform/telemetry/common/telemetry.js",

				"/platform/telemetry/common/telemetryIPC.js",

				"/platform/telemetry/common/telemetryLogAppender.js",

				"/platform/telemetry/common/telemetryService.js",

				"/platform/telemetry/common/telemetryUtils.js",

				"/workbench/api/browser/mainThreadTelemetry.js",

				"/workbench/api/common/extHostTelemetry.js",

				"/workbench/contrib/bracketPairColorizer2Telemetry/browser/\
				 bracketPairColorizer2Telemetry.contribution.js",
				"/workbench/contrib/chat/common/chatServiceTelemetry.js",

				"/workbench/contrib/debug/common/debugTelemetry.js",

				"/workbench/contrib/mergeEditor/browser/telemetry.js",

				"/workbench/contrib/telemetry/browser/telemetry.contribution.\
				 js",
				"/workbench/contrib/terminal/browser/terminalTelemetry.js",

				"/workbench/contrib/terminalContrib/suggest/browser/\
				 terminalSuggestTelemetry.js",
				"/workbench/services/telemetry/browser/telemetryService.js",
			],
		},

		Exclusion {
			Identity:"Test",

			Kind:Kind::Path,

			Patterns:&[
				"/base/parts/ipc/test",

				"/base/parts/ipc/test/*",

				"/base/parts/request/test",

				"/base/parts/request/test/*",

				"/base/parts/sandbox/test",

				"/base/parts/sandbox/test/*",

				"/base/parts/storage/test",

				"/base/parts/storage/test/*",

				"/base/test",

				"/base/test/*",

				"/base/test/**",

				"/editor/contrib/**/test",

				"/editor/contrib/**/test/*",

				"/editor/standalone/test",

				"/editor/standalone/test/*",

				"/editor/test",

				"/editor/test/*",

				"/platform/test",

				"/platform/test/*",

				"/platform/**/test",

				"/platform/**/test/*",

				"/server/test",

				"/server/test/*",

				"/workbench/api/test",

				"/workbench/api/test/*",

				"/workbench/contrib/**/test",

				"/workbench/contrib/**/test/*",

				"/workbench/services/**/test",

				"/workbench/services/**/test/*",

				"/workbench/test",

				"/workbench/test/*",

				"/vs/sessions/test",

				"/vs/sessions/test/*",

				"**/test/**/package.json",

				"**/test/package.json",

				"**/test/**",

				"test/**",

				"**/fixtures/**",

				"**/examples/**",
			],
		},

		Exclusion {
			Identity:"Workbench",

			Kind:Kind::Path,

			Patterns:&[
				"/workbench/contrib/chat",

				"/workbench/contrib/notebook",

				"/workbench/contrib/replNotebook",

				"/workbench/contrib/interactive",

				"/workbench/contrib/testing",

				"/workbench/contrib/timeline",

				"/workbench/contrib/comments",

				"/workbench/contrib/scm",

				"/workbench/contrib/debug",

				"/workbench/contrib/callHierarchy",

				"/workbench/contrib/typeHierarchy",

				"/workbench/contrib/issue",

				"/workbench/contrib/surveys",

				"/workbench/contrib/tags",

				"/workbench/contrib/tasks",

				"/workbench/contrib/remote",

				"/workbench/contrib/remoteTunnel",

				"/workbench/contrib/share",

				"/workbench/contrib/speech",

				"/workbench/contrib/userDataProfile/browser",

				"/workbench/contrib/welcome*",

				"/code/browser/workbench/callback.html",

				"/code/browser/workbench/workbench-dev.html",

				"/code/browser/workbench/workbench.html",

				"/workbench/contrib/webview/browser/pre/fake.html",

				"/workbench/contrib/webview/browser/pre/index-no-csp.html",

				"/workbench/contrib/webview/browser/pre/index.html",

				"/workbench/contrib/terminalContrib/README.md",
			],
		},

		// The built-ins this product does not ship.
		//
		// Ported from Output's `ESBuild/Exclude/BuiltIn.ts`, which is the only
		// record of the decision: these are product choices, not a mechanical
		// rule, so each entry is a statement that the product has no use for
		// that extension. They are path patterns only because the matcher
		// works on tree paths; the decision they encode is functional, and
		// once a feature registry exists each line becomes a feature id whose
		// files are computed instead of listed.
		//
		// Restored feature extensions (no longer excluded): `ipynb` (the
		// notebook serializer), `markdown-math` (the KaTeX notebook
		// renderer), `notebook-renderers` was never excluded, the
		// webview/custom-editor built-ins `simple-browser`, `merge-conflict`
		// and `search-result`, `vscode-test-resolver` (the built-in `test`
		// remote-authority resolver), the dep-free task detectors `grunt`
		// and `jake`, `php-language-features` (its runtime dependency
		// `which@2.0.2` is installed under Element/Rest/node_modules),
		// `npm` (its runtime closure `find-up@5.0.0`,
		// `find-yarn-workspace-root@2.0.0`, `minimatch@5.1.9`,
		// `which-pm@2.2.0`, aliased `which-4 -> which@4.0.0` and
		// `request-light-0.7 -> request-light@0.7.0` is installed in the
		// workspace node_modules/.pnpm store and placed by
		// Extension::Packages), `github-authentication` (its runtime
		// closure `@vscode/extension-telemetry@0.9.9` and
		// `vscode-tas-client@0.3.3` is installed under
		// Element/Rest/node_modules) and `github` (the upstream
		// `"type": "module"` ESM built-in: its `out/` tree stays ESM for
		// `import.meta.url`/`createRequire`, the host supplies
		// `@vscode/internal-github`, and `Extension::Packages` writes a
		// per-extension telemetry facade exposing the named
		// `TelemetryReporter` export over the installed 0.9.9 reporter).
		// Their per-file `out/` entries are compiled by
		// `Extension::Compile`, their declared browser entries by
		// `Extension::Browser`, and their notebook renderer and preview
		// scripts by `Extension::Webview`.
		//
		// Real blockers for the remaining omissions: `copilot` is a bundled
		// `dist/` build with its own esbuild pipeline and is not shipped;
		// `microsoft-authentication` needs the Azure MSAL closure
		// (@azure/msal-node, msal-node-extensions, msal-node-runtime,
		// ms-rest-azure-env) plus its native runtime/keytar mock that is not
		// installed; `vscode-api-tests`, `vscode-colorize-tests` and
		// `vscode-colorize-perf-tests` are upstream test extensions.
		Exclusion {
			Identity:"BuiltIn",

			Kind:Kind::Path,

			Patterns:&[
				"/extensions/microsoft-authentication",

				"/extensions/vscode-api-tests",

				"/extensions/vscode-colorize-tests",

				"/extensions/vscode-colorize-perf-tests",

				"/extensions/copilot",
			],
		},

		Exclusion {
			Identity:"Bootstrap",

			Kind:Kind::Entry,

			Patterns:&[
				"Exclude()",

				"/<name>",

				"main.js",

				"vs/workbench/workbench.web.main.js",

				"/bootstrap-cli.js",

				"/bootstrap-fork.js",

				"/bootstrap-node.js",

				"/bootstrap-server.js",

				"/cli.js",

				"/main.js",

				"/server-cli.js",

				"/server-main.js",

				"/code/node/cli.js",

				"/code/node/cliProcessMain.js",

				"/workbench/workbench.desktop.main.js",
			],
		},

		Exclusion {
			Identity:"Types",

			Kind:Kind::Entry,

			Patterns:&[
				"tsconfig.base.json",

				"tsconfig.exemptions.json",

				"tsconfig.json",

				"tsconfig.monaco.json",

				"tsconfig.tsec.json",

				"tsconfig.vscode-dts.json",

				"tsconfig.vscode-proposed-dts.json",

				".d.ts",

				"vscode-dts/README.md",
			],
		},

		Exclusion {
			Identity:"ChromiumIPC",

			Kind:Kind::Content,

			Patterns:&[
				"ipcRenderer",

				"ipcMain",

				"electron.ipcRenderer",

				"electron.ipcMain",

				"MessagePort",

				"MessagePortMain",

				"electron-sandbox",

				"contextBridge",

				"preload.js",

				"globalThis.electron",

				"MessageChannelMain",

				"vs/base/parts/ipc/electron-*",

				"vs/base/parts/ipc/**/*ipc.electron.{ts,js}",

				"*ipc.mp.{ts,js}",

				"vs/base/parts/sandbox/electron-browser/*",

				"MessageChannel",

				"vs/platform/sharedProcess/**",

				"vs/base/parts/ipc/node/ipc.cp.ts",

				"vs/base/parts/ipc/common/*",

				"IIPCChannel",

				"vs/code/electron-browser/workbench/workbench.{ts,js}",

				"vs/workbench/api/common/extHostExtensionService.ts",

				"/base/parts/ipc/electron-browser/*",

				"/base/parts/ipc/electron-main/*",

				"/base/parts/ipc/common/ipc.electron.js",

				"/base/parts/ipc/electron-browser/ipc.mp.js",

				"/base/parts/ipc/electron-main/ipc.mp.js",

				"/base/parts/ipc/node/ipc.mp.js",

				"/base/parts/ipc/node/ipc.cp.js",

				"/base/parts/sandbox/electron-browser/*",

				"/base/parts/sandbox/electron-main/*",

				"/platform/sharedProcess/electron-browser/*",

				"/platform/sharedProcess/electron-main/*",

				"/platform/sharedProcess/node/*",

				"/platform/utilityProcess/electron-main/*",

				"/platform/native/electron-main/*",

				"INativeHostService",

				"nativeHost:*",

				"/platform/native/electron-browser/nativeHostService.js",

				"/platform/environment/electron-main/*",

				"environment/common/*",

				"/platform/url/electron-main/*",

				"/base/parts/ipc/test/*",
			],
		},

		Exclusion {
			Identity:"Network",

			Kind:Kind::Content,

			Patterns:&[
				"LandFix:NullServiceRegistry",

				"productService",

				"localhost:0",

				"vscode.git",

				"git",

				"open(url)",

				"/platform/update/common/*",

				"/platform/update/electron-main/*",

				"/platform/update/electron-browser/*",

				"/platform/update/browser/*",

				"/workbench/contrib/update/*",

				"/platform/extensionManagement/common/extensionGalleryService.\
				 js",
				"/platform/extensionManagement/common/\
				 extensionGalleryManifestService.js",
				"/platform/extensionManagement/node/\
				 extensionGalleryManifestServiceNode.js",
				"/workbench/services/extensionManagement/browser/\
				 extensionGalleryManifestService.js",
				"/workbench/services/extensionManagement/electron-browser/\
				 extensionTipsService.js",
				"/workbench/contrib/extensions/browser/\
				 extensionRecommendationsService.js",
				"/workbench/contrib/extensions/browser/\
				 extensionsRecommendationsBuiltinFile.js",
				"/workbench/contrib/extensions/browser/\
				 exeBasedRecommendations.js",
				"/workbench/contrib/extensions/browser/keymapRecommendations.\
				 js",
				"/workbench/contrib/extensions/browser/\
				 configBasedRecommendations.js",
				"/platform/telemetry/browser/1dsAppender.js",

				"/platform/telemetry/browser/oneDataSystemAppender.js",

				"/platform/telemetry/common/1dsAppender.js",

				"/platform/telemetry/common/oneDataSystemAppender.js",

				"/platform/telemetry/node/1dsAppender.js",

				"/platform/telemetry/node/oneDataSystemAppender.js",

				"/workbench/services/authentication/browser/\
				 authenticationMcpAccessService.js",
				"/workbench/contrib/scm/browser/githubRepositoryService.js",

				"/platform/mcp/common/mcpGalleryManifestService.js",

				"/workbench/contrib/mcp/browser/mcpGalleryService.js",

				"/workbench/contrib/liveShare/*",

				"/platform/issue/common/issue.js",

				"/workbench/services/issue/browser/issueFormService.js",

				"/workbench/contrib/issue/browser/issueTroubleshoot.js",

				"/workbench/contrib/emergencyAlert/*",

				"/workbench/services/experiment/*",

				"/platform/assignment/*",

				"/workbench/services/assignment/*",

				"/platform/webContentExtractor/*",

				"/workbench/contrib/surveys/*",

				"/workbench/contrib/welcomeBanner/*",

				"/workbench/contrib/welcomeViews/browser/walkthroughBundles.js",
			],
		},
	]
}

use super::{Exclusion::Struct as Exclusion, Kind::Enum as Kind};

#[cfg(test)]
mod Tests {
	/// The restored feature built-ins are shipped; the intentional product
	/// exclusions stay excluded.
	#[test]
	fn Restored_Feature_Extensions_Are_Shipped() {
		let Families = super::Fn();

		let BuiltIn = Families
			.iter()
			.find(|Each| Each.Identity == "BuiltIn")
			.expect("BuiltIn family");

		for Restored in [
			"/extensions/ipynb",

			"/extensions/markdown-math",

			"/extensions/simple-browser",

			"/extensions/merge-conflict",

			"/extensions/search-result",

			"/extensions/vscode-test-resolver",

			"/extensions/grunt",

			"/extensions/jake",

			"/extensions/php-language-features",

			"/extensions/github-authentication",

			"/extensions/github",

			"/extensions/npm",
		] {
			assert!(
				!BuiltIn.Patterns.contains(&Restored),

				"{Restored} must be shipped"
			);
		}

		for Omitted in [
			"/extensions/copilot",

			"/extensions/microsoft-authentication",

			"/extensions/vscode-api-tests",

			"/extensions/vscode-colorize-tests",

			"/extensions/vscode-colorize-perf-tests",
		] {
			assert!(
				BuiltIn.Patterns.contains(&Omitted),

				"{Omitted} stays omitted"
			);
		}
	}

	/// Every `BuiltIn` pattern names exactly one extension directory, so the
	/// copy filter's trailing-slash rule keeps sibling files intact.
	#[test]
	fn BuiltIn_Patterns_Are_Extension_Directories() {
		let Families = super::Fn();

		let BuiltIn = Families
			.iter()
			.find(|Each| Each.Identity == "BuiltIn")
			.expect("BuiltIn family");

		for Pattern in BuiltIn.Patterns {
			assert!(Pattern.starts_with("/extensions/"));

			assert_eq!(Pattern.matches('/').count(), 2);

			assert!(!Pattern.ends_with('/'));
		}
	}
}
