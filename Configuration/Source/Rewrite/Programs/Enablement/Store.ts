// @ts-nocheck
/**
 * Store - forward a write to VS Code's disabled-extension key to Mountain.
 *
 * Inserted at the start of `AbstractStorageService.store` in
 * `platform/storage/common/storage.js`, where `key` and `value` are in scope.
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
