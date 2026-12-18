/*! Sequential dynamic import loader */
// @ts-nocheck
/**
 * Loader - the sequential workbench loader for one import list.
 *
 * `__LAND_IMPORTS__` is the import list as a JSON array of module specifiers;
 * `__LAND_COUNT__` is its length. Each import is awaited in turn, a failure is
 * reported with its index and specifier, and the entry the barrel exported is
 * re-exported.
 */

import { registerSingleton } from '../platform/instantiation/common/extensions.js';

import { IUserDataInitializationService, UserDataInitializationService } from './services/userData/browser/userDataInit.js';

import { SyncDescriptor } from '../platform/instantiation/common/descriptors.js';

const _Imports = __LAND_IMPORTS__;

console.log("[workbench.desktop.main] Loading " + __LAND_COUNT__ + " modules sequentially...");

const _t0 = performance.now();

let _n = 0;

for (let _i = 0; _i < _Imports.length; _i++) {

	if (_i % 10 === 0) {
		console.log("[workbench.desktop.main] " + _n + "/" + __LAND_COUNT__ + ": " + _Imports[_i]);
	}

	try {
		await import(_Imports[_i]);

		_n++;
	} catch (_e) {
		console.error("[workbench.desktop.main] FAILED #" + _i + ": " + _Imports[_i], _e);
	}
}

console.log("[workbench.desktop.main] Done: " + _n + "/" + __LAND_COUNT__ + " in " + (performance.now() - _t0).toFixed(0) + "ms");

registerSingleton(IUserDataInitializationService, new SyncDescriptor(UserDataInitializationService, [], true));

export { main } from './electron-browser/desktop.main.js';
