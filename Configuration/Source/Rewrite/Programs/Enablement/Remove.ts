// @ts-nocheck
/**
 * Remove - forward a removal (empty disabled list) to Mountain.
 *
 * Inserted at the start of `AbstractStorageService.remove` in
 * `platform/storage/common/storage.js`.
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
