/*! Module worker bootstrap */
// @ts-nocheck
/**
 * ModuleBootstrap - the wrapper prepended to a module worker.
 *
 * `__LAND_SCRIPTS__` is replaced by the `import` lines for the caller's scripts
 * and the entry point.
 */

(function () {
	if (typeof globalThis === 'undefined') {
		self.globalThis = self;
	}

	if (typeof MessageChannel === 'undefined') {
		self.MessageChannel = class MessageChannel {
			constructor() {
				this.port1 = new MessagePort();

				this.port2 = new MessagePort();
			}
		};
	}

	if (typeof MessagePort === 'undefined') {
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
