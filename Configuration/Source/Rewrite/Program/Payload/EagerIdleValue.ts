// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/EagerIdleValue.ts: replaces `requestIdleCallback` with a `setTimeout(0)` shim returning a synthetic deadline.
 *
 * @module Payload/EagerIdleValue
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_EAGER_IDLE_VALUE__`.
 * - Replaces `requestIdleCallback` with a `setTimeout(0)` shim returning a synthetic deadline (`timeRemaining: 50`) so `IdleValue` executors run eagerly.
 * - Idempotent at runtime through its own window flag; the build-time marker
 *   guards a second injection.
 *
 * ## Limits
 *
 * - Fragment, not a module: runs at module evaluation before the workbench
 *   boot and depends on the DOM globals it names and on `// @ts-nocheck`.
 * - Swallows its own failures; nothing is logged when the host globals are absent.
 */

(() => {
	// Mountain diagnostic bridge - used instead of console.* in browser context.
	const _CELLog = (Message: string): void => {
		try {
			const Host = (globalThis as any).__LAND_HOST__;

			const Invoke =
				Host && typeof Host.Invoke === "function"
					? Host.Invoke
					: (globalThis as any).__LAND_HOST_INVOKE__;

			if (typeof Invoke === "function") {
				Invoke("MountainIPCInvoke", {
					method: "diagnostic:log",
					params: ["cel-polyfill", Message],
				}).catch(() => {});
			}
		} catch {}
	};

	interface SyntheticIdleDeadline {
		didTimeout: boolean;

		timeRemaining(): number;
	}

	((): void => {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_EAGER_IDLE_VALUE__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		const EagerDeadline: SyntheticIdleDeadline = {
			didTimeout: false,

			timeRemaining: (): number => 50,
		};

		const EagerRequestIdleCallback = (
			Callback: (Deadline: IdleDeadline) => void,
		): number => {
			return window.setTimeout(() => {
				try {
					Callback(EagerDeadline as unknown as IdleDeadline);
				} catch (Error) {
					_CELLog("[LandFix:EagerIdle] " + String(Error));
				}
			}, 0) as unknown as number;
		};

		const EagerCancelIdleCallback = (Identifier: number): void => {
			window.clearTimeout(Identifier);
		};

		(
			window as unknown as {
				requestIdleCallback: typeof EagerRequestIdleCallback;
			}
		).requestIdleCallback = EagerRequestIdleCallback;

		(
			window as unknown as {
				cancelIdleCallback: typeof EagerCancelIdleCallback;
			}
		).cancelIdleCallback = EagerCancelIdleCallback;

		if (typeof globalThis !== "undefined") {
			(globalThis as unknown as Record<string, unknown>)[
				"requestIdleCallback"
			] = EagerRequestIdleCallback;

			(globalThis as unknown as Record<string, unknown>)[
				"cancelIdleCallback"
			] = EagerCancelIdleCallback;
		}

		if (
			typeof self !== "undefined" &&
			(self as unknown) !== (window as unknown)
		) {
			(self as unknown as Record<string, unknown>)[
				"requestIdleCallback"
			] = EagerRequestIdleCallback;

			(self as unknown as Record<string, unknown>)["cancelIdleCallback"] =
				EagerCancelIdleCallback;
		}

		_CELLog(
			"[LandFix:EagerIdleValue] requestIdleCallback collapsed to setTimeout(0); IdleValue executors run eagerly",
		);
	})();
})();
