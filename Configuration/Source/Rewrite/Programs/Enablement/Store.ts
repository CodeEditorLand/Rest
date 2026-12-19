// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Enablement/Store.ts: forwards a disabled-extensions write to Mountain.
 *
 * @module Enablement/Store
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.store` in `platform/storage/common/storage.js`, where `key` and `value` are in scope (mechanism: `Programs.rs` `Enablement_Steps` `Find::Method("store")`, `Place::Before`).
 * - When `key === "extensionsIdentifiers/disabled"`, calls `MountainIPCInvoke` `extensions:setDisabled` with params `[value]` through `__LAND_HOST_INVOKE__` when it is a function.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key` and `value` bindings, `__LAND_HOST_INVOKE__`, and `// @ts-nocheck`.
 * - Ignores every other key and swallows a missing or failing invoke (empty `catch` and `.catch(() => {})`).
 */

if (key === "extensionsIdentifiers/disabled") {

	try {
		const Invoke = __LAND_HOST_INVOKE__;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "extensions:setDisabled",

				params: [value],
			}).catch(() => {});
		}
	} catch {}
}
