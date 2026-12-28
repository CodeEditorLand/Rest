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
 *   patches the webview port map, and
 *   dispatches `cel:services-ready` on `window` once populated.
 * - `__CEL_SERVICES__` exposes `OutputChannelRegistry`
 *   (`Registry.as(Extensions.OutputChannels)` from
 *   `vs/workbench/services/output/common/output.js`) and `Decorations`
 *   (`IDecorationsService` from
 *   `vs/workbench/services/decorations/common/decorations.js`) beside the
 *   existing workbench services, `WorkspaceTrust`
 *   (`IWorkspaceTrustManagementService` from
 *   `vs/platform/workspace/common/workspaceTrust.js`) for Sky's
 *   `sky://workspace/trustChanged` listener, plus the canonical alias keys
 *   `ViewsService`, `QuickInputService`, `ProgressService`, `EditorService`,
 *   `CommandService`, `SCMService`, `SCMViewService`, `Tests`,
 *   `DecorationsService` and `OutputService` (same instances as their short
 *   keys). `SCMView` and `SCMViewService` expose `ISCMViewService` from
 *   `vs/workbench/contrib/scm/common/scm.js` so Sky's SCM shim can listen to
 *   `onDidFocusRepository` and report the selected repository handle to
 *   `ExtHostSCM.$setSelectedSourceControl`. `QuickDiff` and
 *   `QuickDiffService` expose `IQuickDiffService` from
 *   `vs/workbench/contrib/scm/common/quickDiff.js` so Sky's SCM shim can
 *   register its primary quick-diff provider.
 * - `TextFile` (short alias) and `TextFileService`/`textFileService` expose
 *   `ITextFileService` from `vs/workbench/services/textfile/common/textfiles.js`
 *   so Sky's `workspace.save(uri)`/`saveAs(uri)` handlers can save the
 *   requested resource through `save(resource)`/`saveAs(source)` instead of
 *   falling back to the active-editor commands.
 * - `MainThreadLanguages` is a lazily built delegate over the upstream
 *   `MainThreadLanguages` class from
 *   `vs/workbench/api/browser/mainThreadLanguages.js`: its prototype methods
 *   run with the live `ILanguageService`, `IModelService` and
 *   `ITextMateTokenizationService`. Sky's
 *   `sky://language/computeFullSyntaxHighlighting` and
 *   `sky://language/tokensAtPosition` handlers call
 *   `$computeFullSyntaxHighlighting(source, languageId)` and
 *   `$tokensAtPosition(resource, position)` on it, so the upstream workbench
 *   implementation stays the single tokenizer instead of a second grammar
 *   engine in Mountain or Sky.
 * - `TerminalLinkProvider`/`TerminalLinkProviderService`,
 *   `TerminalCompletion`/`TerminalCompletionService`,
 *   `TerminalQuickFix`/`TerminalQuickFixService` and
 *   `TerminalProfile`/`TerminalProfileService` expose the workbench terminal
 *   provider registries (`ITerminalLinkProviderService` from
 *   `vs/workbench/contrib/terminalContrib/links/browser/links.js`,
 *   `ITerminalCompletionService` from
 *   `vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.js`,
 *   `ITerminalQuickFixService` from
 *   `vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.js` and
 *   `ITerminalProfileService` from
 *   `vs/workbench/contrib/terminal/common/terminal.js`) so Sky's terminal
 *   bridge can register link/completion/quick-fix/profile providers that
 *   forward to Cocoon's `$provide*`/`$activateLink` reverse routes.
 * - `CallHierarchyProviderRegistry`/`TypeHierarchyProviderRegistry` (with
 *   `callHierarchyProvider`/`typeHierarchyProvider` aliases) expose the
 *   module-singleton hierarchy registries from
 *   `vs/workbench/contrib/callHierarchy/common/callHierarchy.js` and
 *   `vs/workbench/contrib/typeHierarchy/common/typeHierarchy.js`; the same
 *   instances are attached as optional `callHierarchyProvider`/
 *   `typeHierarchyProvider` fields on the resolved `ILanguageFeaturesService`
 *   instance when it accepts new properties.
 * - `ConfigurationResolver` exposes `IConfigurationResolverService` from
 *   `vs/workbench/services/configurationResolver/common/configurationResolver.js`
 *   so Sky's `InstallTaskService` bootstrap can resolve `${...}` task variables
 *   through `resolveWithInteraction` when Cocoon's `$resolveVariables` reverse
 *   route is unavailable.
 * - `ProblemMatcherRegistry` exposes the tasks module singleton from
 *   `vs/workbench/contrib/tasks/common/problemMatcher.js` so Sky's
 *   `InstallTaskService` can release its `readyPromise` when the
 *   `problemMatchers`/`problemPatterns` extension-point handlers never run
 *   (otherwise `AbstractTaskService` awaits `onReady()` forever and
 *   `getWorkspaceTasks()` / `_executeTask()` / `_reRunTaskCommand()` hang).
 * - `WorkspaceSymbolProviderRegistry` exposes the module-singleton provider
 *   registry from `vs/workbench/contrib/search/common/search.js` (the one
 *   workbench quick open reads through `getWorkspaceSymbols` in
 *   `contrib/search/browser/symbolsQuickAccess.js`), separate from
 *   `ILanguageFeaturesService`; Sky's `InstallLanguageFeatures` registers its
 *   wildcard workspace-symbol provider there so the extension host's
 *   `$provideWorkspaceSymbols` results reach quick open. Its
 *   `register(provider)` takes the provider as the only argument (the
 *   selector-keyed `LanguageFeatureRegistry` shape does not apply).
 * - `TestService`/`Tests` expose `ITestService` from
 *   `vs/workbench/contrib/testing/common/testService.js`;
 *   `TestProfileService`/`TestProfiles` expose `ITestProfileService` from
 *   `vs/workbench/contrib/testing/common/testProfileService.js` and
 *   `TestResultService`/`TestResults` expose `ITestResultService` from
 *   `vs/workbench/contrib/testing/common/testResultService.js` (same
 *   instances as their short keys) so Sky's Testing bridge can register run
 *   profiles and apply live run updates to the workbench result service.
 *   `TestCoverage`/`IFileCoverage` expose the workbench coverage class and
 *   deserializer, and `ApplyTestCoverage(Run, TaskID, Coverage)` appends one
 *   serialized `IFileCoverage` to the live task's `coverage` observable
 *   (creating the `TestCoverage` on first append). The constructed
 *   `TestCoverage`'s `getCoverageDetails(ID, TestID, Token)` relays through
 *   `MountainIPCInvoke` `cocoon:request` method `test.getCoverageDetails`
 *   (`{ coverageID, testID }`) to Cocoon's `ExtHostTesting.$getCoverageDetails`
 *   reverse route and deserializes the returned detail DTOs with
 *   `CoverageDetails.deserialize`; a missing bridge or failed request answers
 *   `[]`.
 * - `LiveTestResult`/`TestLiveTestResult` expose the workbench
 *   `LiveTestResult` class (`testResult.js`) so Sky's Testing bridge can
 *   recognize live results directly instead of only duck-typing
 *   `toJSONWithMessages`.
 * - `Notebook`/`NotebookService` expose `INotebookService` from
 *   `vs/workbench/contrib/notebook/common/notebookService.js`,
 *   `NotebookEditor`/`NotebookEditorService` expose `INotebookEditorService`
 *   from `vs/workbench/contrib/notebook/browser/services/notebookEditorService.js`
 *   and `NotebookModelResolver`/`NotebookEditorModelResolverService` expose
 *   `INotebookEditorModelResolverService` from
 *   `vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.js`
 *   (same instances as their short keys), and
 *   `NotebookKernel`/`NotebookKernelService` expose
 *   `INotebookKernelService` from
 *   `vs/workbench/contrib/notebook/common/notebookKernelService.js`
 *   (`registerKernel`, `getMatchingKernel`, `selectKernelForNotebook`,
 *   `updateKernelNotebookAffinity`, `onDidChangeSelectedNotebooks`), so Sky
 *   registers Mountain's kernels, applies affinity/selection and drives
 *   cell execution; and
 *   `NotebookRendererMessaging`/`NotebookRendererMessagingService` expose
 *   `INotebookRendererMessagingService` from
 *   `vs/workbench/contrib/notebook/common/notebookRendererMessagingService.js`
 *   (`onShouldPostMessage`/`receiveMessage`), so Sky's notebook bridge can
 *   read the workbench notebook documents/editors, exchange renderer
 *   messages and drive notebook UI without re-implementing the service
 *   surface.
 * - `AISettingsSearch` exposes `IAiSettingsSearchService` from
 *   `vs/workbench/services/aiSettingsSearch/common/aiSettingsSearch.js` so
 *   Sky's search bridge can wrap `startSearch` (dispatching Mountain's
 *   `startAISettingsSearch` effect) and feed `handleSearchResult` from
 *   `sky://aiSettingsSearch/result`.
 *   `InlineCompletionsUnification`/`InlineCompletionsUnificationService`
 *   expose `IInlineCompletionsUnificationService` from
 *   `vs/workbench/services/inlineCompletions/common/inlineCompletionsUnification.js`.
 *   `DataChannel`/`DataChannelService` expose `IDataChannelService` and
 *   `LinkPresentation`/`LinkPresentationService` expose
 *   `ILinkPresentationService` from
 *   `vs/platform/dataChannel/common/dataChannel.js` so Sky's editor bridge can
 *   relay `onDidSendData` to `ExtHostDataChannels$onDidReceiveData` and publish
 *   link-presentation provider rules to `ExtHostDataChannels$acceptLinkPresentationRules`.
 * - `ObservableValue`/`observableValue` expose the workbench
 *   `observableValue(name, initial)` factory so Sky's SCM bridge can build
 *   provider observables that workbench `autorun` readers track.
 * - `Range` exposes the workbench `Range` class from
 *   `vs/editor/common/core/range.js` so Sky's Testing bridge can revive test
 *   ranges with the real `IRange` implementation (it falls back to its minimal
 *   `RevivedRange` when a host omits the key).
 * - `WebviewService` (alias `Webview`) exposes `IWebviewService` from
 *   `vs/workbench/contrib/webview/browser/webview.js` (`createWebviewElement`,
 *   `createWebviewOverlay`, `activeWebview`, `onDidChangeActiveWebview`) so
 *   Sky's editor bridge can paint extension editor insets as real webview
 *   view zones (vanilla `MainThreadEditorInsets` creates its inset webview
 *   through the same service).
 * - `Comment`/`CommentService` expose `ICommentService` from
 *   `vs/workbench/contrib/comments/browser/commentService.js` (the
 *   `CommentService` class registered by `comments.contribution.js` under
 *   `ICommentService`). Sky's comments bridge registers one bridge
 *   `ICommentController` per Mountain controller and feeds
 *   `updateComments`/`updateCommentingRanges`/`setCurrentCommentThread` so the
 *   workbench Comments viewlet paints Mountain thread state.
 * - `Tunnel`/`TunnelService` expose `ITunnelService` from
 *   `vs/platform/tunnel/common/tunnel.js` so Sky's
 *   `InstallTunnelForwarding` bridge can register the extension tunnel
 *   provider on the live workbench tunnel service when Mountain emits
 *   `sky://tunnel/provider-changed`; the provider's `forwardPort` routes
 *   through `cocoon:request` `tunnel.forwardPort` and its `dispose` sends
 *   `ExtHostTunnelService$closeTunnel`. The key resolves to null when the
 *   profile registers no tunnel service; the bridge then stays dormant.
 * - `ChatAgent`/`ChatAgentService` expose `IChatAgentService` from
 *   `vs/workbench/contrib/chat/common/participants/chatAgents.js` so Sky's
 *   `InstallChatAgents` bridge can register the upstream `IChatAgent`
 *   implementation for each extension chat participant Mountain announces on
 *   `sky://chat/agent-registered`/`agent-updated`/`agent-unregistered` and
 *   dispose it on unregister; `Chat`/`ChatService` expose `IChatService` from
 *   `vs/workbench/contrib/chat/common/chatService/chatService.js` so the
 *   bridge can resolve inline-reference anchors on the response model when
 *   Mountain emits `sky://chat/anchor-resolve`. The keys resolve to null when
 *   the chat contribution is not loaded; the bridge then stays dormant.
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

import {
	observableValue,
	transaction as ObservableTransaction,
} from "../../base/common/observable.js";

import { Disposable, toDisposable } from "../../base/common/lifecycle.js";

import { ResourceTree } from "../../base/common/resourceTree.js";

import { URI } from "../../base/common/uri.js";

import { IBulkEditService } from "../../editor/browser/services/bulkEditService.js";

import { ICodeEditorService } from "../../editor/browser/services/codeEditorService.js";

import { Range } from "../../editor/common/core/range.js";

import { ILanguageService } from "../../editor/common/languages/language.js";

import { ILanguageFeaturesService } from "../../editor/common/services/languageFeatures.js";

import { IModelService } from "../../editor/common/services/model.js";

import { IClipboardService } from "../../platform/clipboard/common/clipboardService.js";

import {
	CommandsRegistry,
	ICommandService,
} from "../../platform/commands/common/commands.js";

import { IConfigurationService } from "../../platform/configuration/common/configuration.js";

import { IConfigurationResolverService } from "../services/configurationResolver/common/configurationResolver.js";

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

import { IUndoRedoService } from "../../platform/undoRedo/common/undoRedo.js";

import { IUriIdentityService } from "../../platform/uriIdentity/common/uriIdentity.js";

import { ITunnelService } from "../../platform/tunnel/common/tunnel.js";

import { IWorkspaceContextService } from "../../platform/workspace/common/workspace.js";

import { IWorkspaceTrustManagementService } from "../../platform/workspace/common/workspaceTrust.js";

import { IViewDescriptorService } from "../common/views.js";

import { MainThreadLanguages } from "../api/browser/mainThreadLanguages.js";

import { ICustomEditorService } from "../contrib/customEditor/common/customEditor.js";

import { IChatAgentService } from "../contrib/chat/common/participants/chatAgents.js";

import { IChatService } from "../contrib/chat/common/chatService/chatService.js";

import { IDebugService } from "../contrib/debug/common/debug.js";

import { INotebookEditorService } from "../contrib/notebook/browser/services/notebookEditorService.js";

import { INotebookEditorModelResolverService } from "../contrib/notebook/common/notebookEditorModelResolverService.js";

import { INotebookKernelService } from "../contrib/notebook/common/notebookKernelService.js";

import { INotebookRendererMessagingService } from "../contrib/notebook/common/notebookRendererMessagingService.js";

import { INotebookService } from "../contrib/notebook/common/notebookService.js";

import { IQuickDiffService } from "../contrib/scm/common/quickDiff.js";

import { ISCMService, ISCMViewService } from "../contrib/scm/common/scm.js";

import { WorkspaceSymbolProviderRegistry } from "../contrib/search/common/search.js";

import { ITaskService } from "../contrib/tasks/common/taskService.js";

import { ProblemMatcherRegistry } from "../contrib/tasks/common/problemMatcher.js";

import { ITerminalService } from "../contrib/terminal/browser/terminal.js";

import { ITerminalProfileService } from "../contrib/terminal/common/terminal.js";

import { ITerminalLinkProviderService } from "../contrib/terminalContrib/links/browser/links.js";

import { ITerminalQuickFixService } from "../contrib/terminalContrib/quickFix/browser/quickFix.js";

import { ITerminalCompletionService } from "../contrib/terminalContrib/suggest/browser/terminalCompletionService.js";

import { CallHierarchyProviderRegistry } from "../contrib/callHierarchy/common/callHierarchy.js";

import { TypeHierarchyProviderRegistry } from "../contrib/typeHierarchy/common/typeHierarchy.js";

import { ITestProfileService } from "../contrib/testing/common/testProfileService.js";

import { ITestResultService } from "../contrib/testing/common/testResultService.js";

import { ITestService } from "../contrib/testing/common/testService.js";

import { TestCoverage } from "../contrib/testing/common/testCoverage.js";

import { LiveTestResult } from "../contrib/testing/common/testResult.js";

import {
	CoverageDetails,
	IFileCoverage,
} from "../contrib/testing/common/testTypes.js";

import { IWebviewWorkbenchService } from "../contrib/webviewPanel/browser/webviewWorkbenchService.js";

import { IWebviewViewService } from "../contrib/webviewView/browser/webviewViewService.js";

import { IWebviewService } from "../contrib/webview/browser/webview.js";

import { ICommentService } from "../contrib/comments/browser/commentService.js";

import { IActivityService } from "../services/activity/common/activity.js";

import { IAiSettingsSearchService } from "../services/aiSettingsSearch/common/aiSettingsSearch.js";

import { IDecorationsService } from "../services/decorations/common/decorations.js";

import { IEditorGroupsService } from "../services/editor/common/editorGroupsService.js";

import {
	IEditorResolverService,
	RegisteredEditorPriority,
} from "../services/editor/common/editorResolverService.js";

import { IEditorService } from "../services/editor/common/editorService.js";

import { IExtensionService } from "../services/extensions/common/extensions.js";

import { IHostService } from "../services/host/browser/host.js";

import { IInlineCompletionsUnificationService } from "../services/inlineCompletions/common/inlineCompletionsUnification.js";

import { IWorkbenchLayoutService } from "../services/layout/browser/layoutService.js";

import { ILifecycleService } from "../services/lifecycle/common/lifecycle.js";

import {
	IDataChannelService,
	ILinkPresentationService,
} from "../../platform/dataChannel/common/dataChannel.js";

import {
	Extensions,
	IOutputService,
} from "../services/output/common/output.js";

import { IPaneCompositePartService } from "../services/panecomposite/browser/panecomposite.js";

import { ISearchService } from "../services/search/common/search.js";

import { IStatusbarService } from "../services/statusbar/browser/statusbar.js";

import { ITextFileService } from "../services/textfile/common/textfiles.js";

import { ITextMateTokenizationService } from "../services/textMate/browser/textMateTokenizationFeature.js";

import { IWorkbenchThemeService } from "../services/themes/common/workbenchThemeService.js";

import { ITitleService } from "../services/title/browser/titleService.js";

import { IViewsService } from "../services/views/common/viewsService.js";

const ViewsRegistryID = "workbench.registry.view";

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

/**
 * Builds the thin upstream `MainThreadLanguages` delegate Sky calls for the two
 * tokenization Relay methods. The upstream constructor registers ext-host
 * listeners and requires an `IExtHostContext`, so the delegate reuses the
 * upstream prototype methods with the live workbench services instead; every
 * result shape and tokenization step stays owned by the upstream class.
 */
const CreateMainThreadLanguagesDelegate = (InstantiationService) => {

	try {
		const LanguageService = Resolve(
			InstantiationService,

			ILanguageService,
		);

		const ModelService = Resolve(InstantiationService, IModelService);

		const TextMateService = Resolve(
			InstantiationService,

			ITextMateTokenizationService,
		);

		if (!LanguageService || !ModelService || !TextMateService) {
			return null;
		}

		const Delegate = Object.create(MainThreadLanguages.prototype);

		Delegate._languageService = LanguageService;

		Delegate._modelService = ModelService;

		Delegate._textMateService = TextMateService;

		return Delegate;
	} catch {
		return null;
	}
};

const Diagnostic = (Tag, Message) => {

	try {
		const Host = globalThis.__LAND_HOST__;

		const Invoke =
			Host && typeof Host.Invoke === "function"
				? Host.Invoke
				: globalThis.__LAND_HOST_INVOKE__;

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

/**
 * Calls one Mountain IPC handler through the route's bridge-installed host;
 * answers `undefined` when the host is unavailable or the call throws.
 */
const InvokeMountain = (Method, Params) => {

	try {
		const Host = globalThis.__LAND_HOST__;

		const Invoke =
			Host && typeof Host.Invoke === "function"
				? Host.Invoke
				: globalThis.__LAND_HOST_INVOKE__;

		if (typeof Invoke !== "function") {
			return Promise.resolve(undefined);
		}

		return Promise.resolve(
			Invoke("MountainIPCInvoke", { method: Method, params: Params }),
		);
	} catch {
		return Promise.resolve(undefined);
	}
};

const SnapshotViewRegistry = () => {

	try {
		const Containers = Registry.as("workbench.registry.view.containers");

		const Views = Registry.as(ViewsRegistryID);

		const Locations = Containers?.all ?? [];

		const ContainerIDs = Locations.map((Location) =>
			String(Location?.id ?? "<no-id>"),
		);

		const ViewIDs = [];

		try {
			for (const Location of Locations) {
				const Children = Views?.getViews?.(Location) ?? [];

				for (const View of Children) {
					ViewIDs.push(String(View?.id ?? "<no-id>"));
				}
			}
		} catch {
			/* swallow per-container failure - sample what we have */
		}

		return {
			containerSample: ContainerIDs,

			containers: ContainerIDs.length,

			viewSample: ViewIDs,

			views: ViewIDs.length,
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
		// `ILanguageFeaturesService` does not expose the call/type hierarchy
		// registries - they are module singletons. Publish them both as
		// top-level bag keys and as optional fields on the service instance so
		// Sky's `InstallLanguageFeatures` can register hierarchy providers
		// without importing the workbench modules itself.
		const LanguageFeaturesService = Resolve(
			InstantiationService,

			ILanguageFeaturesService,
		);

		try {
			if (LanguageFeaturesService) {
				if (
					LanguageFeaturesService.callHierarchyProvider === undefined
				) {
					LanguageFeaturesService.callHierarchyProvider =
						CallHierarchyProviderRegistry;
				}

				if (
					LanguageFeaturesService.typeHierarchyProvider === undefined
				) {
					LanguageFeaturesService.typeHierarchyProvider =
						TypeHierarchyProviderRegistry;
				}
			}
		} catch {
			/* the service may be frozen; the top-level keys still work */
		}

		globalThis.__CEL_SERVICES__ = {
			Activity: Resolve(InstantiationService, IActivityService),

			AISettingsSearch: Resolve(
				InstantiationService,

				IAiSettingsSearchService,
			),

			ApplyTestCoverage: (Run, TaskID, Coverage) => {
				try {
					if (!Run || typeof TaskID !== "string" || !Coverage) {
						return false;
					}

					const Task = Array.isArray(Run.tasks)

						? Run.tasks.find((Each) => Each?.id === TaskID)

						: undefined;

					if (!Task?.coverage) return false;

					const URIIdentity = Resolve(
						InstantiationService,

						IUriIdentityService,
					);

					const Deserialized = IFileCoverage.deserialize(
						URIIdentity,

						Coverage,
					);

					ObservableTransaction((Tx) => {
						let Value =
							typeof Task.coverage.read === "function"
								? Task.coverage.read(undefined)

								: Task.coverage.get?.();

						if (!Value) {
							Value = new TestCoverage(
								Run,

								TaskID,

								URIIdentity,

								{
									getCoverageDetails: (
										ID,

										TestID,
									) =>
										InvokeMountain(
											"cocoon:request",

											[
												"test.getCoverageDetails",

												{
													coverageID: ID,

													testID: TestID ?? null,
												},
											],
										)
											.then((Result) => {
												return (
													Array.isArray(Result)
														? Result
														: (Result?.value ?? [])
												).map((Item) => {
													try {
														return CoverageDetails.deserialize(
															Item,
														);
													} catch {
														return Item;
													}
												});
											})
											.catch(() => []),
								},
							);

							Value.append(Deserialized, Tx);

							Task.coverage.set(Value, Tx);
						} else {
							Value.append(Deserialized, Tx);
						}
					});

					return true;
				} catch {
					return false;
				}
			},

			// `IBulkEditService.apply(resourceEdits)` is the workbench's
			// transactional edit applier - it handles text edits AND file
			// operations (create/rename/delete) in one undo group. Sky's
			// `sky://workspace/applyEdit` bridge prefers `Services.BulkEdit`
			// over the per-model fallback path.
			BulkEdit: Resolve(InstantiationService, IBulkEditService),

			CallHierarchyProviderRegistry: CallHierarchyProviderRegistry,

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

			// `IChatAgentService` - Sky's `InstallChatAgents` bridge registers
			// the upstream `IChatAgent` implementation for each extension chat
			// participant Mountain announces on `sky://chat/agent-*`, so the
			// workbench chat view lists and invokes the real ext-host agent.
			// `ChatAgent` is the short alias for the same instance.
			ChatAgent: Resolve(InstantiationService, IChatAgentService),

			ChatAgentService: Resolve(
				InstantiationService,

				IChatAgentService,
			),

			// `IChatService` - Sky's `InstallChatAgents` bridge resolves
			// inline-reference anchors on the active response model
			// (`getSession(resource).getRequests()...response.resolveInlineReference`)
			// when Mountain emits `sky://chat/anchor-resolve`, mirroring
			// upstream `MainThreadChatAgents2.$handleAnchorResolve`.
			Chat: Resolve(InstantiationService, IChatService),

			ChatService: Resolve(InstantiationService, IChatService),

			// `ICommentService` - Sky's `InstallComments` bridge registers one
			// bridge comment controller per Mountain controller and applies
			// thread snapshots through `updateComments`, so the workbench
			// Comments viewlet renders the mirrored threads instead of only a
			// DOM event. `CommentService` is the canonical alias for the same
			// instance.
			Comment: Resolve(InstantiationService, ICommentService),

			CommentService: Resolve(InstantiationService, ICommentService),

			Configuration: Resolve(InstantiationService, IConfigurationService),

			// `IConfigurationResolverService` - Sky's `InstallTaskService`
			// bootstrap resolves task `${...}` variables through
			// `resolveWithInteraction` when Cocoon's `$resolveVariables`
			// reverse route is unavailable.
			ConfigurationResolver: Resolve(
				InstantiationService,

				IConfigurationResolverService,
			),

			ContextKey: Resolve(InstantiationService, IContextKeyService),

			CustomEditor: Resolve(InstantiationService, ICustomEditorService),

			DataChannel: Resolve(InstantiationService, IDataChannelService),

			DataChannelService: Resolve(
				InstantiationService,

				IDataChannelService,
			),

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

			DialogService: Resolve(InstantiationService, IDialogService),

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

			FileDialogService: Resolve(
				InstantiationService,

				IFileDialogService,
			),

			Host: Resolve(InstantiationService, IHostService),

			IFileCoverage: IFileCoverage,

			InlineCompletionsUnification: Resolve(
				InstantiationService,

				IInlineCompletionsUnificationService,
			),

			InlineCompletionsUnificationService: Resolve(
				InstantiationService,

				IInlineCompletionsUnificationService,
			),

			Keybinding: Resolve(InstantiationService, IKeybindingService),

			LanguageFeatures: LanguageFeaturesService,

			Languages: Resolve(InstantiationService, ILanguageService),

			// Upstream `MainThreadLanguages` delegate: Sky's
			// `sky://language/computeFullSyntaxHighlighting` and
			// `sky://language/tokensAtPosition` handlers call the upstream
			// `$computeFullSyntaxHighlighting`/`$tokensAtPosition` methods
			// directly. Resolved lazily so workbench startup does not instantiate
			// the TextMate tokenization service early.
			get MainThreadLanguages() {
				return CreateMainThreadLanguagesDelegate(InstantiationService);
			},

			Layout: Resolve(InstantiationService, IWorkbenchLayoutService),

			Lifecycle: Resolve(InstantiationService, ILifecycleService),

			LinkPresentation: Resolve(
				InstantiationService,

				ILinkPresentationService,
			),

			LinkPresentationService: Resolve(
				InstantiationService,

				ILinkPresentationService,
			),

			// The workbench `LiveTestResult` class, exposed so Sky's Testing
			// bridge can recognize/construct live results without relying on
			// duck-typed `toJSONWithMessages` probes.
			LiveTestResult: LiveTestResult,

			Markers: Resolve(InstantiationService, IMarkerService),

			Models: Resolve(InstantiationService, IModelService),

			// `INotebookService` - Sky's notebook bridge reads the workbench
			// notebook documents/serializers (and can create a notebook text
			// model when a serializer is registered) through this service.
			Notebook: Resolve(InstantiationService, INotebookService),

			// `INotebookEditorService` - the live workbench notebook editors
			// (`listNotebookEditors`, `getNotebookEditor`); Sky maps opened
			// notebook URIs to editor ids and posts renderer messages by id.
			NotebookEditor: Resolve(
				InstantiationService,

				INotebookEditorService,
			),

			NotebookEditorModelResolverService: Resolve(
				InstantiationService,

				INotebookEditorModelResolverService,
			),

			NotebookEditorService: Resolve(
				InstantiationService,

				INotebookEditorService,
			),

			// `INotebookKernelService` - Sky's notebook bridge registers each
			// Mountain kernel (`registerKernel`), updates its metadata,
			// applies notebook affinity and observes selection changes so the
			// workbench can execute cells through the kernel object.
			NotebookKernel: Resolve(
				InstantiationService,

				INotebookKernelService,
			),

			NotebookKernelService: Resolve(
				InstantiationService,

				INotebookKernelService,
			),

			// `INotebookEditorModelResolverService` - resolves the notebook
			// editor model for a URI (`resolve(uri)`), the same service the
			// workbench `MainThreadNotebookDocuments` save/open path uses.
			NotebookModelResolver: Resolve(
				InstantiationService,

				INotebookEditorModelResolverService,
			),

			// `INotebookRendererMessagingService` - Sky's notebook bridge
			// subscribes to `onShouldPostMessage` to forward renderer-to-extension
			// messages through `ExtHostNotebookRenderers$postRendererMessage`
			// and can deliver extension-to-renderer messages via
			// `receiveMessage(editorId, rendererId, message)`.
			NotebookRendererMessaging: Resolve(
				InstantiationService,

				INotebookRendererMessagingService,
			),

			NotebookRendererMessagingService: Resolve(
				InstantiationService,

				INotebookRendererMessagingService,
			),

			NotebookService: Resolve(InstantiationService, INotebookService),

			Notification: Resolve(InstantiationService, INotificationService),

			// The workbench's real `observableValue(name, initial)` factory.
			// Sky's SCM bridge uses it to build provider observables that
			// workbench `autorun` readers can track (count, commitTemplate,
			// contextValue, actionButton, statusBarCommands, history/artifact
			// providers); absent this key the bridge falls back to a
			// derived observable wired to the provider's change event.
			ObservableValue: observableValue,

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

			// The tasks module's problem-matcher registry singleton. Its
			// `readyPromise` waits for the `problemMatchers` extension-point
			// handler; Land's workbench never processes extension-point
			// contributions, so Sky's `InstallTaskService` releases the gate.
			ProblemMatcherRegistry: ProblemMatcherRegistry,

			Product: Resolve(InstantiationService, IProductService),

			Progress: Resolve(InstantiationService, IProgressService),

			ProgressService: Resolve(InstantiationService, IProgressService),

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

			QuickInput: Resolve(InstantiationService, IQuickInputService),

			QuickInputService: Resolve(
				InstantiationService,

				IQuickInputService,
			),

			Range: Range,

			RegisteredEditorPriority,

			ResourceTree: ResourceTree,

			SCM: Resolve(InstantiationService, ISCMService),

			SCMService: Resolve(InstantiationService, ISCMService),

			// `ISCMViewService` - Sky's SCM shim listens to
			// `onDidFocusRepository` so the selected repository handle reaches
			// `ExtHostSCM.$setSelectedSourceControl` (vanilla MainThreadSCM
			// uses the same service event). `SCMViewService` is the canonical
			// alias for the same instance.
			SCMView: Resolve(InstantiationService, ISCMViewService),

			SCMViewService: Resolve(
				InstantiationService,

				ISCMViewService,
			),

			Search: Resolve(InstantiationService, ISearchService),

			Statusbar: Resolve(InstantiationService, IStatusbarService),

			Storage: Resolve(InstantiationService, IStorageService),

			TaskService: Resolve(InstantiationService, ITaskService),

			// `ITaskService` - Sky's live task flow starts and stops workbench
			// tasks through this service (`run(task)` / `terminate(task)` over
			// live `Task` instances, enumerated with `getActiveTasks()` /
			// `tasks()`). The dead `sky://task/execute` and `sky://task/terminate`
			// wires were removed with their Sky listeners; the legacy
			// `RPC/CocoonService/Task` handlers are unreachable. `TaskService` is
			// an alias so either key resolves to the same instance.
			Tasks: Resolve(InstantiationService, ITaskService),

			Terminal: Resolve(InstantiationService, ITerminalService),

			TerminalCompletion: Resolve(
				InstantiationService,

				ITerminalCompletionService,
			),

			TerminalCompletionService: Resolve(
				InstantiationService,

				ITerminalCompletionService,
			),

			TerminalLinkProvider: Resolve(
				InstantiationService,

				ITerminalLinkProviderService,
			),

			TerminalLinkProviderService: Resolve(
				InstantiationService,

				ITerminalLinkProviderService,
			),

			TerminalProfile: Resolve(
				InstantiationService,

				ITerminalProfileService,
			),

			TerminalProfileService: Resolve(
				InstantiationService,

				ITerminalProfileService,
			),

			TerminalQuickFix: Resolve(
				InstantiationService,

				ITerminalQuickFixService,
			),

			TerminalQuickFixService: Resolve(
				InstantiationService,

				ITerminalQuickFixService,
			),

			TestCoverage: TestCoverage,

			TestLiveTestResult: LiveTestResult,

			TestProfileService: Resolve(
				InstantiationService,

				ITestProfileService,
			),

			TestProfiles: Resolve(InstantiationService, ITestProfileService),

			TestResultService: Resolve(
				InstantiationService,

				ITestResultService,
			),

			TestResults: Resolve(InstantiationService, ITestResultService),

			TestService: Resolve(InstantiationService, ITestService),

			Tests: Resolve(InstantiationService, ITestService),

			// `ITextFileService` - `TextFile` is the short alias; the
			// canonical `TextFileService`/`textFileService` keys are what
			// Sky's save/saveAs handlers look up first so a requested URI is
			// saved instead of the active editor.
			TextFile: Resolve(InstantiationService, ITextFileService),

			TextFileService: Resolve(InstantiationService, ITextFileService),

			Theme: Resolve(InstantiationService, IThemeService),

			Title: Resolve(InstantiationService, ITitleService),

			ToDisposable: toDisposable,

			// `ITunnelService` - Sky's `InstallTunnelForwarding` bridge mirrors
			// Mountain's active extension tunnel provider onto this service
			// (`setTunnelProvider`/`setTunnelFeatures`) so the Ports view and
			// forwarded-port commands use the real workbench tunnel service;
			// `TunnelService` is the canonical alias for the same instance.
			Tunnel: Resolve(InstantiationService, ITunnelService),

			TunnelService: Resolve(InstantiationService, ITunnelService),

			TreeViewByViewID: (ViewID) => {
				try {
					return (
						Registry.as(ViewsRegistryID)?.getView?.(ViewID)
							?.treeView ?? null
					);
				} catch {
					return null;
				}
			},

			TypeHierarchyProviderRegistry: TypeHierarchyProviderRegistry,

			URI: URI,

			// `IUndoRedoService` - Sky's custom-editor working-copy model pushes
			// resource undo/redo elements here when the extension host reports
			// an edit, so the workbench's undo/redo commands call the model's
			// `webview.customEditor.undo`/`.redo` effects.
			UndoRedo: Resolve(InstantiationService, IUndoRedoService),

			URIIdentity: Resolve(InstantiationService, IUriIdentityService),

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

			// `IWebviewService` - Sky's inset host creates the extension inset
			// webview element through `createWebviewElement` and mounts it in
			// an editor view zone. `Webview` is the canonical alias for the
			// same instance.
			Webview: Resolve(InstantiationService, IWebviewService),

			WebviewPanels: Resolve(
				InstantiationService,

				IWebviewWorkbenchService,
			),

			WebviewService: Resolve(InstantiationService, IWebviewService),

			WebviewViews: Resolve(InstantiationService, IWebviewViewService),

			WorkbenchTheme: Resolve(
				InstantiationService,

				IWorkbenchThemeService,
			),

			Workspace: Resolve(InstantiationService, IWorkspaceContextService),

			// `IWorkspaceTrustManagementService` - Sky's workspace-trust listener
			// (`sky://workspace/trustChanged`) calls `setWorkspaceTrust(trusted)`
			// on this service when Mountain changes trust at runtime, so the
			// workbench restricted-mode banner and trust-gated features update
			// live (previously only the globals/DOM event changed because the
			// service was not exposed).
			WorkspaceTrust: Resolve(
				InstantiationService,

				IWorkspaceTrustManagementService,
			),

			// `WorkspaceSymbolProviderRegistry` is the module-singleton registry
			// behind workbench quick open's workspace-symbol search
			// (`getWorkspaceSymbols`), separate from `ILanguageFeaturesService`.
			// Sky's `InstallLanguageFeatures` registers its wildcard workspace
			// symbol provider here so extension-host `$provideWorkspaceSymbols`
			// replies reach quick open. `register(provider)` takes the provider
			// as its only argument, unlike the selector-keyed language-feature
			// registries.
			WorkspaceSymbolProviderRegistry: WorkspaceSymbolProviderRegistry,

			callHierarchyProvider: CallHierarchyProviderRegistry,

			observableValue: observableValue,

			textFileService: Resolve(InstantiationService, ITextFileService),

			typeHierarchyProvider: TypeHierarchyProviderRegistry,
		};

		// Extension-host activation now runs over Wind's real Cocoon
		// MessagePort. Leave `IExtensionService.activateByEvent` untouched so
		// VS Code activates lazy `onView:*` and other events itself; the old
		// short-circuit skipped view-only extensions once `*` had settled.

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
