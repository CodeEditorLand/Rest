// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Enablement/Store.ts: forwards extension enablement writes to Mountain.
 *
 * @module Enablement/Store
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.store` in `platform/storage/common/storage.js`, where `key`, `value` and `scope` are in scope (mechanism: `Program.rs` `Enablement_Steps` `Find::Method("store")`, `Place::Before`).
 * - When `key === "extensionsIdentifiers/disabled"`, calls `MountainIPCInvoke` `extensions:setDisabled` with params `[value, scope]` through `__LAND_HOST_INVOKE__` when it is a function. Mountain maps `StorageScope.WORKSPACE` (`1`) to its workspace memento and every other scope (`PROFILE` `0`, `APPLICATION` `-1`) to its global memento, so a workspace-scoped write no longer overwrites the global disabled list.
 * - When `key === "extensionsIdentifiers/enabled"`, calls `MountainIPCInvoke` `extensions:setEnabled` with the same `[value, scope]` params. Mountain stores the enabled override list at the matching global/workspace scope and subtracts it from the effective disabled set sent to Cocoon.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key`, `value` and `scope` bindings, `__LAND_HOST_INVOKE__`, and `// @ts-nocheck`.
 * - Ignores every other key. Swallows a missing or failing invoke (empty `catch` and `.catch(() => {})`).
 */

if (
	key === "extensionsIdentifiers/disabled" ||
	key === "extensionsIdentifiers/enabled"
) {

	try {
		const Invoke = __LAND_HOST_INVOKE__;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method:
					key === "extensionsIdentifiers/enabled"
						? "extensions:setEnabled"
						: "extensions:setDisabled",

				params: [value, scope],
			}).catch(() => {});
		}
	} catch {}
}
