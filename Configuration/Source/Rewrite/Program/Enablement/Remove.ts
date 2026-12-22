// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Enablement/Remove.ts: forwards a cleared disabled-extensions list to Mountain.
 *
 * @module Enablement/Remove
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.remove` in `platform/storage/common/storage.js`, where `key` and `scope` are in scope (mechanism: `Program.rs` `Enablement_Steps` `Find::Method("remove")`, `Place::Before`).
 * - When `key === "extensionsIdentifiers/disabled"`, calls `MountainIPCInvoke` `extensions:setDisabled` with params `[[], scope]` through `__LAND_HOST_INVOKE__` when it is a function. Mountain maps `StorageScope.WORKSPACE` (`1`) to its workspace memento and every other scope to its global memento, so clearing the workspace list leaves the global disabled list intact.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key` and `scope` bindings, `__LAND_HOST_INVOKE__`, and `// @ts-nocheck`.
 * - Ignores every other key, including `extensionsIdentifiers/enabled`, and swallows a missing or failing invoke (empty `catch` and `.catch(() => {})`).
 */

if (key === "extensionsIdentifiers/disabled") {

	try {
		const Invoke = __LAND_HOST_INVOKE__;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "extensions:setDisabled",

				params: [[], scope],
			}).catch(() => {});
		}
	} catch {}
}
