// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Enablement/Store.ts: forwards a disabled-extensions write to Mountain.
 *
 * @module Enablement/Store
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.store` in `platform/storage/common/storage.js`, where `key`, `value` and `scope` are in scope (mechanism: `Program.rs` `Enablement_Steps` `Find::Method("store")`, `Place::Before`).
 * - When `key === "extensionsIdentifiers/disabled"`, calls `MountainIPCInvoke` `extensions:setDisabled` with params `[value, scope]` through `__LAND_HOST_INVOKE__` when it is a function. Mountain maps `StorageScope.WORKSPACE` (`1`) to its workspace memento and every other scope (`PROFILE` `0`, `APPLICATION` `-1`) to its global memento, so a workspace-scoped write no longer overwrites the global disabled list.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key`, `value` and `scope` bindings, `__LAND_HOST_INVOKE__`, and `// @ts-nocheck`.
 * - Ignores every other key, including `extensionsIdentifiers/enabled`: Mountain has no enabled-list write handler, so a workspace re-enable is not bridged here. Swallows a missing or failing invoke (empty `catch` and `.catch(() => {})`).
 */

if (key === "extensionsIdentifiers/disabled") {

	try {
		const Invoke = __LAND_HOST_INVOKE__;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "extensions:setDisabled",

				params: [value, scope],
			}).catch(() => {});
		}
	} catch {}
}
