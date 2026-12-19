// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Enablement/Remove.ts: forwards a cleared disabled-extensions list to Mountain.
 *
 * @module Enablement/Remove
 *
 * ## Contract
 *
 * - Inserted at the start of `AbstractStorageService.remove` in `platform/storage/common/storage.js` (mechanism: `Programs.rs` `Enablement_Steps` `Find::Method("remove")`, `Place::Before`).
 * - When `key === "extensionsIdentifiers/disabled"`, calls `MountainIPCInvoke` `extensions:setDisabled` with params `[[]]` through `__LAND_HOST_INVOKE__` when it is a function.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `key` binding, `__LAND_HOST_INVOKE__`, and `// @ts-nocheck`.
 * - Ignores every other key and swallows a missing or failing invoke (empty `catch` and `.catch(() => {})`).
 */

if (key === "extensionsIdentifiers/disabled") {

	try {
		const Invoke = __LAND_HOST_INVOKE__;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "extensions:setDisabled",

				params: [[]],
			}).catch(() => {});
		}
	} catch {}
}
