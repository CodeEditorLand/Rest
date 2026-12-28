// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Boot/Main.ts: workbench boot call with marks, diagnostics, and phase advances.
 *
 * @module Boot/Main
 *
 * ## Contract
 *
 * - Replaces `result.main(configuration);` in `vs/code/electron-browser/workbench/workbench.js` (mechanism: `Program.rs` `Boot_Steps` `Find::Member_Call_Statement("result", "main")`, `Place::Replace`); `__LAND_ANCHOR__` is the matched call.
 * - Boot sequence: `performance.mark("land:wb:main")`, log `wb:boot` pre-main context, `Advance(3)`, `await __LAND_ANCHOR__`, `performance.mark("land:wb:mainDone")`, log `wb:boot` post-main with the navigation-entry count, then `setTimeout(() => Advance(4), 1500)`.
 * - `Log(Tag, Message, ...Extras)`: sends `MountainIPCInvoke` `diagnostic:log` through the host invoke; swallows failures.
 * - `Advance(Phase)`: sends `MountainIPCInvoke` `lifecycle:advancePhase` and marks `land:wb:phase:<Phase>:sent`, `:error` on rejection, or `:threw` on throw.
 * - On any throw in the boot body: marks `land:wb:mainError` and sends one `diagnostic:log` with the error message and a 400-character stack slice.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `configuration`, `location`, `performance`, `setTimeout`, `__LAND_ANCHOR__`, and `__LAND_HOST_INVOKE__`, and on `// @ts-nocheck`.
 * - The top-level `await __LAND_ANCHOR__` is valid in the workbench ES module and is why `Rewrite::Ast::Placeholder` retries this fragment with the module TypeScript source type after the CommonJS parse refuses it.
 * - `__LAND_HOST_INVOKE__` is a placeholder `Rewrite::Program` replaces with the active host template's `Invoke` binding, which names the bridge-installed `globalThis.__LAND_HOST__?.Invoke`; it is not a Tauri probe.
 * - Invoke failures are swallowed by empty `catch` blocks or `.catch`; nothing is logged when `__LAND_HOST_INVOKE__` is not a function.
 * - `Advance` marks `:sent` even when `Invoke` is not a function; `:error` only fires when the invoke result's `.catch` runs.
 */

performance.mark("land:wb:main");

/** One host invoke probe for every boot call: the bridge-installed host seam (`__LAND_HOST__`). */
const HostInvoke = () => __LAND_HOST_INVOKE__;

try {

	/** Sends one `diagnostic:log` call to the host; failures are swallowed. */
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

	/** Sends one `lifecycle:advancePhase` call to the host and marks the outcome. */
	const Advance = (Phase: number) => {
		try {
			const Invoke = HostInvoke();

			if (typeof Invoke === "function") {
				Invoke("MountainIPCInvoke", {
					method: "lifecycle:advancePhase",

					params: [Phase],
				}).catch(() => {
					performance.mark("land:wb:phase:" + Phase + ":error");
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
			folderURI: configuration?.folderUri ?? null,

			windowID: configuration?.windowId ?? null,

			workspace: configuration?.workspace ?? null,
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
