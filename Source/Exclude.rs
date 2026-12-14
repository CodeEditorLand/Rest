//! # Exclude: the modules a product does not ship, as families of patterns
//!
//! ## What this is
//!
//! Fifteen families, each a name, a matcher kind and the patterns that family
//! declares, transcribed from Output's `ESBuild/Exclude/*.ts`. A product names
//! the families it does not ship; nothing is deleted by pattern.
//!
//! ## Why it exists
//!
//! Output expressed exclusion as an esbuild glob per family and applied it
//! while walking the build. The patterns are the decision; the walk was only
//! how it was applied. Keeping them as data lets a product select a closure
//! instead of a filename test, and lets a content pattern - which is not a path
//! at all - be refused as an exclusion rather than silently treated as one.
//!
//! ## What it refuses
//!
//! - A content family matched against a path: `Path` answers nothing for those
//!   families, and `Content` needs the text.
//! - A wildcard that crosses a segment: `*` is a subtree prefix here, not a
//!   single-segment glob. That is broader than esbuild's `*` and matches the
//!   intent of every list below, which pairs `dir` with `dir/*`.

/// How a family matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	/// Patterns are paths inside the module root.
	Path,

	/// Patterns are file names; the module's name must equal one.
	Entry,

	/// Patterns are text that must appear in the module.
	Content,
}

/// One exclusion family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Family {
	/// The family's name.
	pub Identity:&'static str,

	/// How its patterns match.
	pub Kind:Kind,

	/// The patterns the family declares.
	pub Patterns:&'static [&'static str],
}

/// Every family, in the order the files are listed.
pub fn Families() -> Vec<Family> {
	vec![
		Family {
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
		Family {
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
		Family {
			Identity:"NLS",

			Kind:Kind::Path,

			Patterns:&["nls.metadata.json", "/**/nls.metadata.json"],
		},
		Family {
			Identity:"Potential",

			Kind:Kind::Path,

			Patterns:&[
				"/platform/profiling/*",
				"/platform/cssDev/*",
				"/base/common/marked",
				"/base/browser/dompurify",
			],
		},
		Family { Identity:"Server", Kind:Kind::Path, Patterns:&["/server/"] },
		Family {
			Identity:"Standalone",

			Kind:Kind::Path,

			Patterns:&[
				"/editor/standalone/*",
				"/editor/editor.main.js",
				"/editor/contrib/snippet/browser/snippet.md",
			],
		},
		Family {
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
		Family {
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
		Family {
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
				"/workbench/contrib/userDataSync/browser",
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
		// `copilot` and `vscode-colorize-perf-tests` were dropped by the
		// placement's own list but never named here - the two declarations
		// disagreed, which is what prompted the port. Whoever owns the product
		// should confirm this set rather than inherit it.
		Family {
			Identity:"BuiltIn",

			Kind:Kind::Path,

			Patterns:&[
				"/extensions/php-language-features",
				"/extensions/npm",
				"/extensions/grunt",
				"/extensions/jake",
				"/extensions/ipynb",
				"/extensions/markdown-math",
				"/extensions/media-preview",
				"/extensions/merge-conflict",
				"/extensions/github-authentication",
				"/extensions/microsoft-authentication",
				"/extensions/search-result",
				"/extensions/simple-browser",
				"/extensions/vscode-api-tests",
				"/extensions/vscode-colorize-tests",
				"/extensions/vscode-test-resolver",
			],
		},
		Family {
			Identity:"WebWorker",

			Kind:Kind::Path,

			Patterns:&[
				"/workbench/api/worker/*",
				"/workbench/services/extensions/browser/\
				 webWorkerExtensionHost.js",
				"/workbench/services/extensions/worker/*",
			],
		},
		Family {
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
		Family {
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
		Family {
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
		Family {
			Identity:"Network",

			Kind:Kind::Content,

			Patterns:&[
				"LandFix:NullServiceRegistry",
				"productService",
				"localhost:0",
				"Output/Source/Plugin/Transform/StripProductURLs.ts",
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
				"/workbench/api/common/extHostAuthentication.js",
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

/// The families that own a module path.
pub fn Path(Module:&str) -> Vec<Family> {
	let Normalised = Module.replace('\\', "/");

	Families()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Path => {
					Each.Patterns
						.iter()
						.any(|Pattern| PathMatch(&Normalised, Pattern))
				},

				Kind::Entry => {
					Each.Patterns
						.iter()
						.any(|Pattern| EntryMatch(&Normalised, Pattern))
				},

				Kind::Content => false,
			}
		})
		.collect()
}

/// Whether one module path matches one pattern, as a glob.
pub fn Matches(Module:&str, Pattern:&str) -> bool {
	PathMatch(&Module.replace('\\', "/"), Pattern)
}

/// Whether one path matches one pattern.
///
/// The patterns are globs, not suffixes: `*` matches one path segment, `**`
/// matches any number of segments, and a pattern is anchored to the module root
/// only loosely - it may start at any segment, because the tree the pattern is
/// written against is not always the tree it is applied to.
///
/// The previous matcher understood only a trailing `/*` and treated every other
/// wildcard literally, so `**/test/**` and `electron-*` were inert: they
/// matched nothing while appearing to exclude something. Matching more is only
/// a change of evidence here - `Path` reports families, it never deletes - but
/// an inert pattern is worse than a broad one, because it reads as a decision.
fn PathMatch(Module:&str, Pattern:&str) -> bool {
	let Segments:Vec<&str> =
		Module.split('/').filter(|Each| !Each.is_empty()).collect();

	let Wanted:Vec<&str> =
		Pattern.split('/').filter(|Each| !Each.is_empty()).collect();

	Anchored(&Segments, &Wanted)
}

/// A pattern may begin at any segment of the module path.
fn Anchored(Module:&[&str], Pattern:&[&str]) -> bool {
	match Pattern.is_empty() {
		true => {
			return true;
		},

		false => {},
	}

	match Segments(Module, Pattern) {
		true => true,

		false => {
			match Module.is_empty() {
				true => false,

				false => Anchored(&Module[1..], Pattern),
			}
		},
	}
}

/// Segment-wise glob matching.
fn Segments(Module:&[&str], Pattern:&[&str]) -> bool {
	// A trailing `*` is a subtree in this data set: the historic patterns use
	// it to mean "everything under this directory", and reading it as one
	// segment would silently drop matches that were intended.
	if Pattern == ["*"] {
		return true;
	}

	match Pattern.first() {
		None => {
			return Module.is_empty();
		},

		Some(&"**") => {
			match Segments(Module, &Pattern[1..]) {
				true => true,

				false => {
					match Module.is_empty() {
						true => false,

						false => Segments(&Module[1..], Pattern),
					}
				},
			}
		},

		Some(Each) => {
			match Module.first() {
				None => false,

				Some(Name) => {
					Segment(Name, Each) && Segments(&Module[1..], &Pattern[1..])
				},
			}
		},
	}
}

/// Whether one segment matches one pattern segment, with `*` inside it.
fn Segment(Name:&str, Pattern:&str) -> bool {
	let Name:Vec<char> = Name.chars().collect();

	let Pattern:Vec<char> = Pattern.chars().collect();

	let mut At = 0usize;

	let mut Want = 0usize;

	let mut Star:Option<usize> = None;

	let mut Resume = 0usize;

	while At < Name.len() {
		match Pattern.get(Want) {
			Some('*') => {
				Star = Some(Want);

				Resume = At;

				Want += 1;
			},

			Some(Each) => {
				match *Each == Name[At] {
					true => {
						At += 1;

						Want += 1;
					},

					false => {
						match Star {
							Some(Back) => {
								Want = Back + 1;

								Resume += 1;

								At = Resume;
							},

							None => {
								return false;
							},
						}
					},
				}
			},

			None => {
				match Star {
					Some(Back) => {
						Want = Back + 1;

						Resume += 1;

						At = Resume;
					},

					None => {
						return false;
					},
				}
			},
		}
	}

	while Pattern.get(Want) == Some(&'*') {
		Want += 1;
	}

	Want == Pattern.len()
}

/// Whether one file name matches one entry pattern.
fn EntryMatch(Module:&str, Pattern:&str) -> bool {
	let Name = Module.rsplit('/').next().unwrap_or("");

	Name == Pattern.trim_start_matches('/')
}

/// The families whose content patterns appear in a module.
pub fn Content(Text:&str) -> Vec<Family> {
	Families()
		.into_iter()
		.filter(|Each| {
			match Each.Kind {
				Kind::Content => {
					Each.Patterns.iter().any(|Pattern| Text.contains(Pattern))
				},

				_ => false,
			}
		})
		.collect()
}
