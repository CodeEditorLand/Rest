// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Terminal/Body.ts: the `_localPtyService` method for `Rewrite::Terminal`.
 *
 * @module Terminal/Body
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Program()` into
 *   `OUT_DIR/Rewrite/Program/Terminal/Body.js`; `Terminal.rs` includes that
 *   output and locates the `async _connectToDirectProxy()` method as an OXC
 *   `MethodDefinition` span.
 * - `Rewrite::Terminal::Apply` splices the extracted method into
 *   `vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js`,
 *   replacing the Electron `acquirePort` method.
 * - Routes every pty operation through `this._localPtyService` (the `localPty`
 *   channel proxy) instead of Electron's
 *   `vscode:createPtyHostMessageChannel` MessagePort.
 * - Carries the `[Land] Bypass acquirePort` marker comment `Rewrite::Terminal`
 *   checks for idempotence.
 *
 * ## Limits
 *
 * - Fragment, not a module: the class wrapper exists only so esbuild parses a
 *   method declaration; only the method text is spliced, never the class.
 * - Depends on the target module's `this`, `DeferredPromise` and
 *   `DisposableStore` bindings, hence `// @ts-nocheck`.
 * - `onProcessData`, `onProcessExit`, `onProcessReady` and `onDidChangeProperty`
 *   are fed by Mountain's `sky://terminal/*` events (the last through the
 *   `localPty.onDidChangeProperty` row in the Rest IPC bridge);
 *   `onProcessReplay`, `onProcessOrphanQuestion` and `onDidRequestDetach`
 *   subscribe to the same proxy but Mountain emits no matching events today,
 *   so those callbacks stay silent until the host gains them.
 */

class TerminalBody {

	async _connectToDirectProxy() {
		/*! [Land] Bypass acquirePort('vscode:createPtyHostMessageChannel'); */
		// Tauri has no Electron utility-process MessagePort. Route every
		// pty operation through the existing _localPtyService channel
		// proxy (mainProcessService.getChannel('localPty') -> Mountain's
		// localPty:* IPC).
		if (this._directProxyClientEventually) {
			await this._directProxyClientEventually.p;

			return;
		}

		this._logService.debug(
			"[Land] Starting pty host (localPtyService direct)",
		);

		const directProxyClientEventually = new DeferredPromise();

		this._directProxyClientEventually = directProxyClientEventually;

		// Use _localPtyService AS the directProxy. Same interface, same
		// methods, same events - just one extra IPC hop per data frame.
		this._directProxy = this._localPtyService;

		this._directProxyDisposables.clear();

		const store = new DisposableStore();

		this._directProxyDisposables.value = store;

		// Forward process events from _localPtyService into the pty
		// instances. Mirrors the upstream attachments inside the
		// acquirePort then-callback.
		store.add(
			this._localPtyService.onProcessData((e) =>
				this._ptys.get(e.id)?.handleData(e.event),
			),
		);

		store.add(
			this._localPtyService.onDidChangeProperty((e) =>
				this._ptys.get(e.id)?.handleDidChangeProperty(e.property),
			),
		);

		store.add(
			this._localPtyService.onProcessExit((e) => {
				const pty = this._ptys.get(e.id);

				if (pty) {
					pty.handleExit(e.event);

					pty.dispose();

					this._ptys.delete(e.id);
				}
			}),
		);

		store.add(
			this._localPtyService.onProcessReady((e) =>
				this._ptys.get(e.id)?.handleReady(e.event),
			),
		);

		store.add(
			this._localPtyService.onProcessReplay((e) =>
				this._ptys.get(e.id)?.handleReplay(e.event),
			),
		);

		store.add(
			this._localPtyService.onProcessOrphanQuestion((e) =>
				this._ptys.get(e.id)?.handleOrphanQuestion(),
			),
		);

		store.add(
			this._localPtyService.onDidRequestDetach((e) =>
				this._onDidRequestDetach.fire(e),
			),
		);

		// Resolve the deferred. Future _connectToDirectProxy() callers see
		// the resolved promise and return immediately.
		directProxyClientEventually.complete(this._localPtyService);

		this._onPtyHostConnected.fire();

		// Eagerly fetch the backend's environment for memoization
		this.getEnvironment();
	}
}
