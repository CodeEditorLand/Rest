// @ts-nocheck
/**
 * Remove - forward a removal (empty disabled list) to Mountain.
 *
 * Inserted at the start of `AbstractStorageService.remove` in
 * `platform/storage/common/storage.js`.
 */

if (key === "extensionsIdentifiers/disabled") {

	try {
		const Invoke =
			(globalThis as any).__TAURI_INTERNALS__?.invoke ??
			(globalThis as any).__TAURI__?.core?.invoke ??
			(globalThis as any).__TAURI__?.invoke;

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "extensions:setDisabled",

				params: [[]],
			}).catch(() => {});
		}
	} catch {}
}
