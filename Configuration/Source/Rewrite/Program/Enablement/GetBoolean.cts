// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Enablement/GetBoolean.ts: `AbstractStorageService.getBoolean` overlay read.
 *
 * @module Enablement/GetBoolean
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.getBoolean` in
 *   `platform/storage/common/storage.js` by `Programs.rs` `Enablement_Steps`
 *   (`Find::Method("getBoolean")`, `Place::Before`), where `key` and `scope`
 *   are in scope.
 * - When `globalThis.__CEL_OVERRIDE_STORAGE__` holds `<scope>:<key>`, returns
 *   that value instead of reading storage.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key` and `scope` bindings and
 *   on `// @ts-nocheck`.
 * - The bag value is returned as-is; no type check against `fallbackValue`.
 */

{
	const __CEL_O = (globalThis as any).__CEL_OVERRIDE_STORAGE__;

	if (__CEL_O) {
		const __CEL_K = scope + ":" + key;

		if (Object.prototype.hasOwnProperty.call(__CEL_O, __CEL_K)) {
			return __CEL_O[__CEL_K];
		}
	}
}
