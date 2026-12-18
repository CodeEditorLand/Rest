// @ts-nocheck
/**
 * Main - the workbench boot call: marks, diagnostics and phase advances.
 *
 * Replaces `result.main(configuration);`. `__LAND_ANCHOR__` is the statement
 * the compiler substitutes with the matched call.
 */

performance.mark("land:wb:main");

/** One host invoke probe for every boot call: the HostTemplate `Invoke` port. */
const HostInvoke = () =>
	(globalThis as any).__TAURI_INTERNALS__?.invoke ??
	(globalThis as any).__TAURI__?.core?.invoke ??
	(globalThis as any).__TAURI__?.invoke;

try {

	const Log = (Tag: string, Message: string, ...Extras: unknown[]) => {
		try {
			const Invoke = HostInvoke();

			if (typeof Invoke === "function") {
				Invoke("MountainIPCInvoke", {
					method: "diagnostic:log",

					params: [Tag, Message, ...Extras],
				});
			}
		} catch {}
	};

	const Advance = (Phase: number) => {
		try {
			const Invoke = HostInvoke();

			if (typeof Invoke === "function") {
				Invoke("MountainIPCInvoke", {
					method: "lifecycle:advancePhase",

					params: [Phase],
				}).catch(() => {
					performance.mark(
						"land:wb:phase:" + Phase + ":error",
					);
				});
			}

			performance.mark("land:wb:phase:" + Phase + ":sent");
		} catch {
			performance.mark("land:wb:phase:" + Phase + ":threw");
		}
	};

	Log(
		"wb:boot",

		"pre-main href=" + location.href + " search=" + location.search,

		{
			folderUri: configuration?.folderUri ?? null,

			workspace: configuration?.workspace ?? null,

			windowId: configuration?.windowId ?? null,
		},
	);

	Advance(3);

	await __LAND_ANCHOR__;

	performance.mark("land:wb:mainDone");

	Log(
		"wb:boot",

		"post-main completed",

		"reloadCount=" +
			(performance.getEntriesByType
				? (performance.getEntriesByType("navigation")?.length ?? -1)
				: -1),
	);

	setTimeout(() => Advance(4), 1500);
} catch (_e: any) {

	performance.mark("land:wb:mainError");

	try {
		const Invoke = HostInvoke();

		if (typeof Invoke === "function") {
			Invoke("MountainIPCInvoke", {
				method: "diagnostic:log",

				params: [
					"wb:boot",

					"main-threw",

					String(_e?.message || _e),

					String(_e?.stack || "").slice(0, 400),
				],
			});
		}
	} catch {}
}
