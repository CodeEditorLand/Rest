// @ts-nocheck
/*! Sequential dynamic import loader */
/**
 * # Rest/Configuration/Source/Rewrite/Program/Sequential/Loader.ts: the sequential workbench loader for one import list.
 *
 * @module Sequential/Loader
 *
 * ## Contract
 *
 * - `__LAND_IMPORTS__` is replaced with the import list as a JSON array of module specifiers and `__LAND_COUNT__` with its length (mechanism: `Program.rs` `Sequential_Loader_For`).
 * - Resolves every specifier against `import.meta.url` and injects a `<link rel="modulepreload">` for each one so the webview fetches and parses all top-level modules in parallel before evaluation begins.
 * - Awaits each `import(specifier)` in order, counting successes in `_n` and logging a progress line at index 0 and every tenth index; a failed import is logged with its index and specifier and does not abort the loop (mechanism: `try`/`catch`).
 * - Registers `IUserDataInitializationService` as a singleton `SyncDescriptor(UserDataInitializationService, [], true)` and re-exports `main` from `./electron-browser/desktop.main.js`.
 *
 * ## Limits
 *
 * - Relies on the surrounding workbench module tree for its three relative imports.
 * - A failed import is skipped, not retried; the final log still reports the successful count.
 */

import { SyncDescriptor } from "../platform/instantiation/common/descriptors.js";

import { registerSingleton } from "../platform/instantiation/common/extensions.js";

import {
	IUserDataInitializationService,
	UserDataInitializationService,
} from "./services/userData/browser/userDataInit.js";

/** The import list, rendered from `__LAND_IMPORTS__` as a JSON array. */
const _Imports = __LAND_IMPORTS__;

/**
 * Resolve every specifier against this module so the browser can preload the
 * exact URLs. Evaluation still happens in the ordered loop below; preloading
 * only moves the fetch/parse work off the serial path.
 */
const _Resolved = _Imports.map(
	(Specifier) => new URL(Specifier, import.meta.url).href,
);

console.log(
	"[workbench.desktop.main] Preloading " +
		_Resolved.length +
		" modules in parallel...",
);

for (const _Href of _Resolved) {

	const _Preload = document.createElement("link");

	_Preload.rel = "modulepreload";

	_Preload.href = _Href;

	(document.head || document.documentElement).appendChild(_Preload);
}

console.log(
	"[workbench.desktop.main] Loading " +
		__LAND_COUNT__ +
		" modules sequentially...",
);

/** Performance timestamp at the start of the load loop. */
const _t0 = performance.now();

/** Number of modules imported successfully so far. */
let _n = 0;

for (let _i = 0; _i < _Imports.length; _i++) {

	if (_i % 10 === 0) {
		console.log(
			"[workbench.desktop.main] " +
				_n +
				"/" +
				__LAND_COUNT__ +
				": " +
				_Imports[_i],
		);
	}

	try {
		await import(_Imports[_i]);

		_n++;
	} catch (_e) {
		console.error(
			"[workbench.desktop.main] FAILED #" + _i + ": " + _Imports[_i],

			_e,
		);
	}
}

console.log(
	"[workbench.desktop.main] Done: " +
		_n +
		"/" +
		__LAND_COUNT__ +
		" in " +
		(performance.now() - _t0).toFixed(0) +
		"ms",
);

registerSingleton(
	IUserDataInitializationService,

	new SyncDescriptor(UserDataInitializationService, [], true),
);

export { main } from "./electron-browser/desktop.main.js";
