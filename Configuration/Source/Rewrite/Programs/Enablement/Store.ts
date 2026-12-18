// @ts-nocheck
/**
 * Store - forward a write to VS Code's disabled-extension key to Mountain.
 *
 * Inserted at the start of `AbstractStorageService.store` in
 * `platform/storage/common/storage.js`, where `key` and `value` are in scope.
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

				params: [value],
			}).catch(() => {});
		}
	} catch {}
}
