// @ts-nocheck
/*! Module worker bootstrap */
/**
 * # Rest/Configuration/Source/Rewrite/Program/Worker/ModuleBootstrap.ts: the wrapper prepended to a module worker.
 *
 * @module Worker/ModuleBootstrap
 *
 * ## Contract
 *
 * - Installs `self.globalThis = self` when `globalThis` is undefined, and a minimal in-memory `MessagePort`/`MessageChannel` pair when either global is missing. Each `MessagePort` supports `onmessage`, `onmessageerror`, `postMessage`, `start`, `close`, `addEventListener('message', ...)` and `removeEventListener('message', ...)`; `postMessage` delivers asynchronously to the paired port through a microtask, so a worker that relies on `MessageChannel` for its IPC does not deadlock.
 * - `__LAND_SCRIPTS__` is replaced with one `import '<Specifier>';` line per caller script followed by the entry point (mechanism: `Program.rs` `Worker_Module_Bootstrap` / `Fill_Scripts`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the worker `self` global and on `// @ts-nocheck`.
 * - The fallback port carries structured-clone-free values only: `postMessage` passes the value as-is and does not implement transferables, ports, or `onmessageerror`.
 * - The fallback pair is not a browser `MessagePort`: there is no event-loop integration beyond the microtask, and `start`/`close` only toggle delivery.
 */

(function () {
	if (typeof globalThis === "undefined") {
		self.globalThis = self;
	}

	if (typeof MessagePort === "undefined") {
		/**
		 * Minimal in-memory `MessagePort` stand-in: messages are delivered to
		 * the paired port asynchronously, so channel protocols that rely on
		 * `MessageChannel` keep working in a worker without the native class.
		 */
		self.MessagePort = class MessagePort {
			constructor() {
				this.onmessage = null;

				this.onmessageerror = null;

				this._listeners = new Set();

				this._other = null;

				this._closed = false;
			}

			postMessage(data) {
				const Other = this._other;

				if (!Other || this._closed || Other._closed) return;

				const Deliver = () => {
					Other._dispatch(data);
				};

				if (typeof queueMicrotask === "function") {
					queueMicrotask(Deliver);
				} else {
					Promise.resolve().then(Deliver);
				}
			}

			_dispatch(data) {
				if (this._closed) return;

				const Event = { data: data, target: this };

				try {
					if (typeof this.onmessage === "function") {
						this.onmessage(Event);
					}
				} catch (error) {}

				for (const Listener of Array.from(this._listeners)) {
					try {
						Listener.call(this, Event);
					} catch (error) {}
				}
			}

			start() {}

			close() {
				this._closed = true;

				this._other = null;
			}

			addEventListener(type, listener) {
				if (type === "message" && typeof listener === "function") {
					this._listeners.add(listener);
				}
			}

			removeEventListener(type, listener) {
				if (type === "message") {
					this._listeners.delete(listener);
				}
			}
		};
	}

	if (typeof MessageChannel === "undefined") {
		/** Minimal `MessageChannel` stand-in with two paired `MessagePort`s. */
		self.MessageChannel = class MessageChannel {
			constructor() {
				this.port1 = new MessagePort();

				this.port2 = new MessagePort();

				this.port1._other = this.port2;

				this.port2._other = this.port1;
			}
		};
	}
})();

__LAND_SCRIPTS__;
