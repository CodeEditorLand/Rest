//! # Worker::Bootstrap: the wrapper a worker needs
//!
//! ## What this is
//!
//! The code prepended to a worker: the polyfills for its context, the
//! scripts the caller asked for, the entry point, and - for a shared worker
//! - the port handshake.
//!
//! ## Why it exists
//!
//! A worker file cannot rely on `globalThis`, `MessageChannel` or
//! `MessagePort` in every host, and VS Code's workers expect the classic
//! globals. The wrapper is generated text, so it is one function of the
//! kind, the entry and the scripts.
//!
//! ## What it refuses
//!
//! - A second polyfill set: `Module` and `Classic` each have one, and the
//!   shared handshake reuses the classic set.
//! - An entry outside the worker: the entry is imported or `importScripts`ed by
//!   name, never inlined.
//! - A silent kind: the match has one arm per kind.
//!
//! Implementation detail: `Module`, `Classic`, `Shared`, `ModulePolyfill`
//! and `ClassicPolyfill` are the wrappers, used by `Fn` alone.

use crate::Worker::Kind;

/// Generate the bootstrap for one worker.
pub fn Fn(Kind:&Kind::Enum, Entry:&str, Scripts:&[String]) -> String {
	match Kind {
		Kind::Enum::Module => Module(Entry, Scripts),

		Kind::Enum::Classic => Classic(Entry, Scripts),
	}
}

/// The module-worker wrapper.
fn Module(Entry:&str, Scripts:&[String]) -> String {
	let mut Code = String::new();

	Code.push_str("// Module worker bootstrap\n");

	Code.push_str(&ModulePolyfill());

	for Each in Scripts {
		Code.push_str(&format!("import '{}';\n", Each));
	}

	Code.push_str(&format!("import '{}';\n", Entry));

	Code
}

/// The classic-worker wrapper.
fn Classic(Entry:&str, Scripts:&[String]) -> String {
	let mut Code = String::new();

	Code.push_str("// Classic worker bootstrap\n");

	Code.push_str(&ClassicPolyfill());

	for Each in Scripts {
		Code.push_str(&format!("importScripts('{}');\n", Each));
	}

	Code.push_str(&format!("importScripts('{}');\n", Entry));

	Code
}

/// The shared-worker handshake, over the classic wrapper.
fn Shared(Entry:&str) -> String {
	let mut Code = String::new();

	Code.push_str("// Shared worker bootstrap\n");

	Code.push_str(
		r#"
self.onconnect = function(event) {
    const port = event.ports[0];

    port.onmessage = function(event) {
        self.dispatchEvent(new MessageEvent('message', event));
    };

    port.start();
};
"#,
	);

	Code.push_str(&ClassicPolyfill());

	Code.push_str(&format!("importScripts('{}');\n", Entry));

	Code
}

/// The polyfills a module worker needs.
fn ModulePolyfill() -> String {
	r#"
(function() {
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

"#
	.to_string()
}

/// The polyfills a classic worker needs.
fn ClassicPolyfill() -> String {
	r#"
(function() {
    if (typeof globalThis === 'undefined') {
        self.globalThis = self;
    }
})();

"#
	.to_string()
}
