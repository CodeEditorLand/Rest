// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts: exposes the live workbench services to the shell.
 *
 * @module Payload/CELExposeAccessor
 *
 * ## Contract
 *
 * - Compiled by `Configuration/Build.rs` `Scripts()` to
 *   `OUT_DIR/Rewrite/Program/Payload/CELExposeAccessor.js` and written by
 *   `Expose::Files` to `vs/workbench/browser/CELExposeAccessor.js` in the
 *   built workbench tree.
 * - `ExposeAccessor(InstantiationService)`: stashes
 *   `__CEL_INSTANTIATION_SERVICE__` and the flat `__CEL_SERVICES__` facade,
 *   patches `IExtensionService.activateByEvent` and the webview port map, and
 *   dispatches `cel:services-ready` on `window` once populated.
 * - `__CEL_SERVICES__` exposes `OutputChannelRegistry`
 *   (`Registry.as(Extensions.OutputChannels)` from
 *   `vs/workbench/services/output/common/output.js`) and `Decorations`
 *   (`IDecorationsService` from
 *   `vs/workbench/services/decorations/common/decorations.js`) beside the
 *   existing workbench services, plus the canonical alias keys
 *   `ViewsService`, `QuickInputService`, `ProgressService`, `EditorService`,
 *   `CommandService`, `SCMService`, `Tests`, `DecorationsService` and
 *   `OutputService` (same instances as their short keys). `QuickDiff` and
 *   `QuickDiffService` expose `IQuickDiffService` from
 *   `vs/workbench/contrib/scm/common/quickDiff.js` so Sky's SCM shim can
 *   register its primary quick-diff provider.
 * - `OnWorkbenchReady(Workbench)`: stashes `__CEL_WORKBENCH__` and dispatches
 *   `cel:workbench-ready` on `window`.
 * - Imported by the three workbench-creating modules (`web.main.js` and
 *   `desktop.main.js` import `ExposeAccessor`; `web.factory.js` imports
 *   `ExposeAccessor` and `OnWorkbenchReady`) through `Expose::Fn`.
 * - `MUST` keep the exported names `ExposeAccessor` and `OnWorkbenchReady`:
 *   `Expose::Fn` injects `import { ExposeAccessor as __CEL_ExposeAccessor,
 *   OnWorkbenchReady as __CEL_OnWorkbenchReady }`.
 *
 * ## Limits
 *
 * - Relative imports resolve at the final on-disk location
 *   (`vs/workbench/browser/CELExposeAccessor.js`), not at this source path;
 *   `// @ts-nocheck` is required and the compile must preserve imports.
 * - Every service resolution and patch swallows its own failure; a missing
 *   service or registry yields `null` rather than throwing.
 */

import { VSBuffer } from "../../base/common/buffer.js";

import { Emitter } from "../../base/common/event.js";

import { Disposable, toDisposable } from "../../base/common/lifecycle.js";

import { ResourceTree } from "../../base/common/resourceTree.js";

import { URI } from "../../base/common/uri.js";

import { IBulkEditService } from "../../editor/browser/services/bulkEditService.js";

import { ICodeEditorService } from "../../editor/browser/services/codeEditorService.js";

import { ILanguageService } from "../../editor/common/languages/language.js";

import { ILanguageFeaturesService } from "../../editor/common/services/languageFeatures.js";

import { IModelService } from "../../editor/common/services/model.js";

import { IClipboardService } from "../../platform/clipboard/common/clipboardService.js";

import {
	CommandsRegistry,
	ICommandService,
} from "../../platform/commands/common/commands.js";

import { IConfigurationService } from "../../platform/configuration/common/configuration.js";

import { IContextKeyService } from "../../platform/contextkey/common/contextkey.js";

import {
	IDialogService,
	IFileDialogService,
} from "../../platform/dialogs/common/dialogs.js";

import { IFileService } from "../../platform/files/common/files.js";

import { IKeybindingService } from "../../platform/keybinding/common/keybinding.js";

import { IMarkerService } from "../../platform/markers/common/markers.js";

import { INotificationService } from "../../platform/notification/common/notification.js";

import { IProductService } from "../../platform/product/common/productService.js";

import { IProgressService } from "../../platform/progress/common/progress.js";

import { IQuickInputService } from "../../platform/quickinput/common/quickInput.js";

import { Registry } from "../../platform/registry/common/platform.js";

import { IStorageService } from "../../platform/storage/common/storage.js";

import { IThemeService } from "../../platform/theme/common/themeService.js";

import { IUriIdentityService } from "../../platform/uriIdentity/common/uriIdentity.js";

import { IWorkspaceContextService } from "../../platform/workspace/common/workspace.js";

import { IViewDescriptorService } from "../common/views.js";

import { ICustomEditorService } from "../contrib/customEditor/common/customEditor.js";

import { IDebugService } from "../contrib/debug/common/debug.js";

import { IQuickDiffService } from "../contrib/scm/common/quickDiff.js";

import { ISCMService } from "../contrib/scm/common/scm.js";

import { ITaskService } from "../contrib/tasks/common/taskService.js";

import { ITerminalService } from "../contrib/terminal/browser/terminal.js";

import { ITestService } from "../contrib/testing/common/testService.js";

import { IWebviewWorkbenchService } from "../contrib/webviewPanel/browser/webviewWorkbenchService.js";

import { IWebviewViewService } from "../contrib/webviewView/browser/webviewViewService.js";

import { IActivityService } from "../services/activity/common/activity.js";

import { IDecorationsService } from "../services/decorations/common/decorations.js";

import { IEditorGroupsService } from "../services/editor/common/editorGroupsService.js";

import {
	IEditorResolverService,
	RegisteredEditorPriority,
} from "../services/editor/common/editorResolverService.js";

import { IEditorService } from "../services/editor/common/editorService.js";

import { IExtensionService } from "../services/extensions/common/extensions.js";

import { IHostService } from "../services/host/browser/host.js";

import { IWorkbenchLayoutService } from "../services/layout/browser/layoutService.js";

import { ILifecycleService } from "../services/lifecycle/common/lifecycle.js";

import {
	Extensions,
	IOutputService,
} from "../services/output/common/output.js";

import { IPaneCompositePartService } from "../services/panecomposite/browser/panecomposite.js";

import { ISearchService } from "../services/search/common/search.js";

import { IStatusbarService } from "../services/statusbar/browser/statusbar.js";

import { ITextFileService } from "../services/textfile/common/textfiles.js";

import { IWorkbenchThemeService } from "../services/themes/common/workbenchThemeService.js";

import { ITitleService } from "../services/title/browser/titleService.js";

import { IViewsService } from "../services/views/common/viewsService.js";

const ViewsRegistryID = "workbench.registry.view";

const ViewContainersRegistryID = "workbench.registry.view.containers";

const Resolve = (Service, Decorator) => {

	try {
		return Service.invokeFunction((Accessor) => Accessor.get(Decorator));
	} catch {
		return null;
	}
};

const ResolveRegistry = (ID) => {

	try {
		return Registry.as(ID);
	} catch {
		return null;
	}
};

const Diagnostic = (Tag, Message) => {

	try {
		const Tauri = globalThis.__TAURI__;

		const Invoke =
			globalThis.__TAURI_INTERNALS__?.invoke ??
			Tauri?.core?.invoke ??
			Tauri?.invoke;

		if (typeof Invoke !== "function") {
			return;
		}

		const Result = Invoke("MountainIPCInvoke", {
			method: "diagnostic:log",
			params: [Tag, Message],
		});

		if (Result && typeof Result.catch === "function") {
			Result.catch(() => {});
		}
	} catch {
		/* renderer may have torn down; never throw out of a diagnostic */
	}
};

const SnapshotViewRegistry = () => {

	try {
		const Containers = Registry.as(ViewContainersRegistryID);

		const Views = Registry.as(ViewsRegistryID);

		const Locations = Containers?.all ?? [];

		const ContainerIds = Locations.map((Location) =>
			String(Location?.id ?? "<no-id>"),
		);

		const ViewIds = [];

		try {
			for (const Location of Locations) {
				const Children = Views?.getViews?.(Location) ?? [];

				for (const View of Children) {
					ViewIds.push(String(View?.id ?? "<no-id>"));
				}
			}
		} catch {
			/* swallow per-container failure - sample what we have */
		}

		return {
			containerSample: ContainerIds,

			containers: ContainerIds.length,

			viewSample: ViewIds,

			views: ViewIds.length,
		};
	} catch (Error) {
		return {
			containers: -1,

			error: String(Error?.message ?? Error),

			views: -1,
		};
	}
};

/**
 * Patch site #1: invoked from `BrowserMain.open()` (and its desktop twin)
 * immediately after `const instantiationService = workbench.startup();`.
 *
 * Stashes the live `IInstantiationService` plus a flat `__CEL_SERVICES__`
 * facade so Sky's bridges can resolve any workbench service synchronously
 * without re-implementing a parallel UI surface.
 */
export const ExposeAccessor = (InstantiationService) => {

	globalThis.__CEL_INSTANTIATION_SERVICE__ = InstantiationService;

	try {
		globalThis.__CEL_SERVICES__ = {
			Activity: Resolve(InstantiationService, IActivityService),

			// `IBulkEditService.apply(resourceEdits)` is the workbench's
			// transactional edit applier - it handles text edits AND file
			// operations (create/rename/delete) in one undo group. Sky's
			// `sky://workspace/applyEdit` bridge prefers `Services.BulkEdit`
			// over the per-model fallback path.
			BulkEdit: Resolve(InstantiationService, IBulkEditService),

			Clipboard: Resolve(InstantiationService, IClipboardService),

			// Monaco editor service - needed for ICodeEditorService.
			// registerDecorationType + setDecorationsByType so extensions'
			// `editor.setDecorations(decorationType, ranges)` actually
			// paints visible decorations (squiggles, gutter icons, inline
			// hints). Without this, every extension that uses
			// `createTextEditorDecorationType` silently no-ops. Both keys
			// expose the SAME instance so the Sky bridge's pre-existing
			// `Services.CodeEditorService.listCodeEditors()` call site
			// and the new `Services.CodeEditor.registerDecorationType(...)`
			// site both resolve to the live workbench service.
			CodeEditor: Resolve(InstantiationService, ICodeEditorService),

			CodeEditorService: Resolve(
				InstantiationService,

				ICodeEditorService,
			),

			CommandRegistry: CommandsRegistry,

			CommandService: Resolve(InstantiationService, ICommandService),

			Commands: Resolve(InstantiationService, ICommandService),

			Configuration: Resolve(InstantiationService, IConfigurationService),

			ContextKey: Resolve(InstantiationService, IContextKeyService),

			CustomEditor: Resolve(InstantiationService, ICustomEditorService),

			Debug: Resolve(InstantiationService, IDebugService),

			// Resource decorations service - Sky's bridge probes
			// `registerDecorationsProvider` / `getDecoration` for explorer
			// and editor decorations.
			Decorations: Resolve(InstantiationService, IDecorationsService),

			DecorationsService: Resolve(
				InstantiationService,

				IDecorationsService,
			),

			Dialog: Resolve(InstantiationService, IDialogService),

			Disposable: Disposable,

			Editor: Resolve(InstantiationService, IEditorService),

			EditorGroups: Resolve(InstantiationService, IEditorGroupsService),

			EditorResolver: Resolve(
				InstantiationService,

				IEditorResolverService,
			),

			EditorService: Resolve(InstantiationService, IEditorService),

			Emitter: Emitter,

			Extension: Resolve(InstantiationService, IExtensionService),

			File: Resolve(InstantiationService, IFileService),

			FileDialog: Resolve(InstantiationService, IFileDialogService),

			Host: Resolve(InstantiationService, IHostService),

			Keybinding: Resolve(InstantiationService, IKeybindingService),

			LanguageFeatures: Resolve(
				InstantiationService,

				ILanguageFeaturesService,
			),

			Languages: Resolve(InstantiationService, ILanguageService),

			Layout: Resolve(InstantiationService, IWorkbenchLayoutService),

			Lifecycle: Resolve(InstantiationService, ILifecycleService),

			Markers: Resolve(InstantiationService, IMarkerService),

			Models: Resolve(InstantiationService, IModelService),

			Notification: Resolve(InstantiationService, INotificationService),

			// `IOutputService.getChannel(id).append(text)` is the only
			// path that actually paints into the Output panel. Sky's
			// `sky://output/append` previously routed through the
			// workbench *logger* (a diagnostic console sink) which never
			// surfaced in the panel - exposing the real service lets
			// the bridge call `Output?.getChannel(id)?.append(text)`.
			Output: Resolve(InstantiationService, IOutputService),

			// `IOutputChannelRegistry` - Sky's `EnsureOutputChannel` registers
			// a channel descriptor here before asking `IOutputService` for
			// the live channel. The registry is installed by
			// `vs/workbench/services/output/common/output.js` itself
			// (`Registry.add(Extensions.OutputChannels, ...)`), which this
			// module imports statically, so the lookup is populated at
			// module evaluation.
			OutputChannelRegistry: ResolveRegistry(Extensions.OutputChannels),

			OutputService: Resolve(InstantiationService, IOutputService),

			PaneComposite: Resolve(
				InstantiationService,

				IPaneCompositePartService,
			),

			Product: Resolve(InstantiationService, IProductService),

			Progress: Resolve(InstantiationService, IProgressService),

			ProgressService: Resolve(InstantiationService, IProgressService),

			QuickInput: Resolve(InstantiationService, IQuickInputService),

			QuickInputService: Resolve(
				InstantiationService,

				IQuickInputService,
			),

			// `IQuickDiffService` - Sky's SCM shim registers its primary
			// quick-diff provider here (`addQuickDiffProvider`) so the
			// workbench gutter/editor invokes the extension's
			// `provideOriginalResource` through Cocoon's reverse route.
			// `QuickDiffService` is the canonical alias for the same instance.
			QuickDiff: Resolve(InstantiationService, IQuickDiffService),

			QuickDiffService: Resolve(
				InstantiationService,

				IQuickDiffService,
			),

			RegisteredEditorPriority,

			ResourceTree: ResourceTree,

			SCM: Resolve(InstantiationService, ISCMService),

			SCMService: Resolve(InstantiationService, ISCMService),

			Search: Resolve(InstantiationService, ISearchService),

			Statusbar: Resolve(InstantiationService, IStatusbarService),

			Storage: Resolve(InstantiationService, IStorageService),

			TaskService: Resolve(InstantiationService, ITaskService),

			// `ITaskService` - Sky's `sky://task/execute` and `sky://task/terminate`
			// bridges start and stop workbench tasks through this service
			// (`run(task)` / `terminate(task)` over live `Task` instances,
			// enumerated with `getActiveTasks()` / `tasks()`). `TaskService` is an
			// alias so either key resolves to the same instance. Without this,
			// Mountain's `RPC/CocoonService/Task/ExecuteTask.rs` emit had no
			// consumer and Run Task never started a task.
			Tasks: Resolve(InstantiationService, ITaskService),

			Terminal: Resolve(InstantiationService, ITerminalService),

			TestService: Resolve(InstantiationService, ITestService),

			Tests: Resolve(InstantiationService, ITestService),

			TextFile: Resolve(InstantiationService, ITextFileService),

			Theme: Resolve(InstantiationService, IThemeService),

			Title: Resolve(InstantiationService, ITitleService),

			ToDisposable: toDisposable,

			TreeViewByViewId: (ViewId) => {
				try {
					const Reg = Registry.as(ViewsRegistryID);

					const Descriptor = Reg?.getView?.(ViewId);

					return Descriptor?.treeView ?? null;
				} catch {
					return null;
				}
			},

			URI: URI,

			UriIdentity: Resolve(InstantiationService, IUriIdentityService),

			// The workbench's OWN VSBuffer class. Channel shims that emit
			// `ReadableStreamEventPayload<VSBuffer>` (Wind's
			// `readFileStream` listen bridge) MUST wrap with this exact
			// class: `DiskFileSystemProviderClient` discriminates data vs
			// error via `instanceof VSBuffer`, so a duplicate module copy
			// makes every data chunk register as an error
			// ("Unknown (FileSystemError)") and every editor open fail.
			VSBuffer: VSBuffer,

			ViewDescriptor: Resolve(
				InstantiationService,

				IViewDescriptorService,
			),

			ViewRegistrySnapshot: SnapshotViewRegistry,

			Views: Resolve(InstantiationService, IViewsService),

			ViewsService: Resolve(InstantiationService, IViewsService),

			WebviewPanels: Resolve(
				InstantiationService,

				IWebviewWorkbenchService,
			),

			WebviewViews: Resolve(InstantiationService, IWebviewViewService),

			WorkbenchTheme: Resolve(
				InstantiationService,

				IWorkbenchThemeService,
			),

			Workspace: Resolve(InstantiationService, IWorkspaceContextService),
		};

		// Defensive monkey-patch: short-circuit `IExtensionService.activateByEvent`
		// for `onView:<viewId>` events - but only once the `*` activation
		// pass has settled. WebviewViewPane.activate() awaits
		// `await this.extensionService.activateByEvent("onView:" + this.id)`
		// BEFORE it calls `webviewViewService.resolve(...)`; under Land the
		// EagerExtensionActivation polyfill fires `activateByEvent("*")` at
		// workbench-loaded, so per-view events become redundant AFTER that
		// pass completes - and Cocoon's RequestRoutingHandler doesn't
		// short-circuit them, so the workbench's standard codepath can hang
		// the pane forever waiting on a Cocoon round-trip that never settles.
		//
		// Three phases per `onView:*` call:
		//   1. before any `*` activation started -> pass through to the
		//      original so lazily-activated view extensions still activate;
		//   2. `*` in flight -> return the in-flight `*` promise so the pane
		//      waits for the bulk pass instead of issuing its own round-trip;
		//   3. `*` settled -> resolve immediately (every contribution that
		//      could match `onView:X` was already pulled in by `*`).
		try {
			const ExtensionSvc = Resolve(
				InstantiationService,

				IExtensionService,
			);

			if (
				ExtensionSvc &&
				typeof ExtensionSvc.activateByEvent === "function" &&
				!ExtensionSvc.__CEL_PATCHED_ONVIEW__
			) {
				const Original =
					ExtensionSvc.activateByEvent.bind(ExtensionSvc);

				let StarSettled = false;

				let StarInFlight = null;

				ExtensionSvc.activateByEvent = function (Event) {
					if (Event === "*") {
						const Result = Original(Event);

						StarInFlight = Promise.resolve(Result).then(
							() => {
								StarSettled = true;
							},

							() => {
								// Even a rejected `*` pass means every
								// extension had its activation attempted -
								// re-running per-view events would not help.
								StarSettled = true;
							},
						);

						return Result;
					}

					if (
						typeof Event === "string" &&
						Event.indexOf("onView:") === 0
					) {
						if (StarSettled) {
							return Promise.resolve();
						}

						if (StarInFlight) {
							return StarInFlight;
						}

						return Original(Event);
					}

					return Original(Event);
				};

				ExtensionSvc.__CEL_PATCHED_ONVIEW__ = true;

				Diagnostic(
					"cel-services",

					"activateByEvent onView:* short-circuit installed (gated on * settling)",
				);
			}
		} catch (PatchError) {
			Diagnostic(
				"cel-services",

				`activateByEvent patch failed: ${String(PatchError?.message ?? PatchError)}`,
			);
		}

		// Window-level webview-ready interceptor. The workbench's
		// `WebviewElement._registerMessageHandler` listens for
		// `e.data.channel === "webview-ready"` and captures `e.ports[0]`
		// as the iframe's MessagePort. Under WKWebView the port-transfer
		// can occasionally drop, leaving `_messagePort` undefined and
		// every `setHtml(html)` call enqueued forever. Mirror the iframe
		// ID -> port association in a globalThis side-map keyed by the
		// `target` field (which is the workbench-supplied iframe ID) so
		// SkyBridge or any future recovery path can replay content via a
		// stored port if the official handler missed it.
		try {
			if (typeof window !== "undefined" && window.addEventListener) {
				const Land = globalThis;

				if (!Land.__CEL_WEBVIEW_PORT_MAP__) {
					Land.__CEL_WEBVIEW_PORT_MAP__ = new Map();
				}

				if (!Land.__CEL_WEBVIEW_READY_HOOKED__) {
					Land.__CEL_WEBVIEW_READY_HOOKED__ = true;

					window.addEventListener(
						"message",

						(MessageEvent) => {
							try {
								const Data = MessageEvent?.data;

								if (
									Data &&
									Data.channel === "webview-ready" &&
									typeof Data.target === "string" &&
									MessageEvent.ports &&
									MessageEvent.ports.length > 0
								) {
									Land.__CEL_WEBVIEW_PORT_MAP__.set(
										Data.target,

										MessageEvent.ports[0],
									);

									Diagnostic(
										"webview-port",

										`captured webview-ready target=${Data.target} origin=${MessageEvent.origin}`,
									);
								}
							} catch {
								/* swallow - never throw out of a message
								   listener; the workbench has its own
								   listener that handles the same event */
							}
						},

						true,
					);
				}
			}
		} catch (PortError) {
			Diagnostic(
				"webview-port",

				`hook failed: ${String(PortError?.message ?? PortError)}`,
			);
		}

		try {
			if (typeof window !== "undefined") {
				window.dispatchEvent(new CustomEvent("cel:services-ready"));
			}
		} catch {
			/* renderer may not have a window in headless tests */
		}

		Diagnostic("cel-services", "ready (sync via static import)");

		// ── Shim activation (gated behind TierShim) ──
		try {
			const landShimInit = (globalThis as any).LandShimInit;

			if (typeof landShimInit === "function") {
				landShimInit(InstantiationService);
			}
		} catch {
			/* shim not loaded or failed - non-fatal */
		}
	} catch (Error) {
		Diagnostic(
			"cel-services",

			`resolve-failed: ${String(Error?.message ?? Error)}`,
		);
	}
};

/**
 * Patch site #2: invoked from `web.factory.js`'s `create().then(...)` callback
 * right after `workbenchPromise.complete(workbench);`. Stashes the IWorkbench
 * facade and signals readiness so Sky-side listeners that were waiting on
 * the workbench being fully attached to the DOM can fire synchronously.
 */
export const OnWorkbenchReady = (Workbench) => {

	globalThis.__CEL_WORKBENCH__ = Workbench;

	try {
		if (typeof window !== "undefined") {
			window.dispatchEvent(new CustomEvent("cel:workbench-ready"));
		}
	} catch {
		/* renderer may not have a window in headless tests */
	}
};
