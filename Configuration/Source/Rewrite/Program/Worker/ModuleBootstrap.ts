// @ts-nocheck
/*! Module worker bootstrap */
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/ModuleBootstrap.ts: the wrapper prepended to a module worker.
 *
 * @module Worker/ModuleBootstrap
 *
 * ## Contract
 *
 * - Installs `self.globalThis = self` when `globalThis` is undefined, a minimal `MessageChannel` class (two `MessagePort`s) when `MessageChannel` is undefined, and a no-op `MessagePort` class (with `onmessage`, `onmessageerror`, `postMessage`, `start`, `close`) when `MessagePort` is undefined.
 * - `__LAND_SCRIPTS__` is replaced with one `import '<Specifier>';` line per caller script followed by the entry point (mechanism: `Programs.rs` `Worker_Module_Bootstrap` / `Fill_Scripts`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the worker `self` global and on `// @ts-nocheck`.
 * - The `MessagePort` stub never delivers messages; it only satisfies construction and method calls.
 * - The `MessageChannel` stub's constructor calls the global `MessagePort`, so it relies on the `MessagePort` stub installed by the following block.
 */

(function () {
	if (typeof globalThis === 'undefined') {
		self.globalThis = self;
	}

	if (typeof MessageChannel === 'undefined') {
		/** Minimal `MessageChannel` stand-in with two `MessagePort`s. */
		self.MessageChannel = class MessageChannel {
			constructor() {
				this.port1 = new MessagePort();

				this.port2 = new MessagePort();
			}
		};
	}

	if (typeof MessagePort === 'undefined') {
		/** Minimal `MessagePort` stand-in whose methods do nothing. */
		self.MessagePort = class MessagePort {
			constructor() {
				this.onmessage = null;

				this.onmessageerror = null;
			}

			postMessage(data) {}

			start() {}

			close() {}
		};
	}
})();

__LAND_SCRIPTS__
