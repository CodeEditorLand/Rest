// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/StripBackgroundPolling.ts: wraps `setInterval` and long `setTimeout`.
 *
 * @module Payload/StripBackgroundPolling
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_STRIP_BACKGROUND_POLLING__`.
 * - Wraps `setInterval` and long `setTimeout` (>= 30 s) to suppress timers whose stack names a dead-poll module (telemetry, update, gallery, recommendations, tunnels). The stock user-data-sync modules (`userDataSyncService`, `userDataAutoSyncService`, `userDataSyncMachinesService`, `settingsSync`) are deliberately NOT denied: Settings Sync is a stock workbench flow and its timers must run unmodified once the sync-store backend is configured.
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
	function StripBackgroundPolling(): void {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_STRIP_BACKGROUND_POLLING__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		const DenyFragments: Array<string> = [
			"telemetryService",

			"telemetryUtils",

			"telemetryLogAppender",

			"1dsAppender",

			"oneDataSystemAppender",

			"errorTelemetry",

			"updateService",

			"abstractUpdateService",

			"extensionGalleryService",

			"extensionsTipsService",

			"extensionRecommendationsService",

			"exeBasedRecommendations",

			"keymapRecommendations",

			"configBasedRecommendations",

			"remoteAgentService",

			"remoteTunnelService",

			"liveShare",

			"issueService",

			"surveyService",

			"experimentService",

			"assignmentService",

			"mcpGalleryService",

			"welcomeBanner",

			"walkthroughs",
		];

		function CallerMatchesDeny(): boolean {
			try {
				const Stack = new Error().stack ?? "";

				for (const Fragment of DenyFragments) {
					if (Stack.indexOf(Fragment) >= 0) {
						return true;
					}
				}

				return false;
			} catch {
				return false;
			}
		}

		const OriginalSetInterval = window.setInterval.bind(window);

		const OriginalSetTimeout = window.setTimeout.bind(window);

		let Suppressed = 0;

		const SuppressedRingBuffer: Array<string> = [];

		const PatchedSetInterval = function (this: Window): number {
			if (CallerMatchesDeny()) {
				Suppressed++;

				if (SuppressedRingBuffer.length < 32) {
					try {
						SuppressedRingBuffer.push(
							(new Error().stack ?? "")
								.split("\n")
								.find(
									(Line) =>
										Line.indexOf("anonymous") < 0 &&
										Line.length > 0,
								) ?? "(unknown)",
						);
					} catch {
						/* ignore */
					}
				}

				return 0;
			}

			const Args = Array.prototype.slice.call(
				arguments,
			) as Array<unknown>;

			return (
				OriginalSetInterval as unknown as (
					...Argv: Array<unknown>
				) => number
			).apply(window, Args);
		};

		(
			window as unknown as { setInterval: typeof PatchedSetInterval }
		).setInterval = PatchedSetInterval;

		const PatchedSetTimeout = function (
			this: Window,

			_Callback: TimerHandler,

			Delay?: number,
		): number {
			if (
				typeof Delay === "number" &&
				Delay >= 30000 &&
				CallerMatchesDeny()
			) {
				Suppressed++;

				return 0;
			}

			const Args = Array.prototype.slice.call(
				arguments,
			) as Array<unknown>;

			return (
				OriginalSetTimeout as unknown as (
					...Argv: Array<unknown>
				) => number
			).apply(window, Args);
		};

		(
			window as unknown as { setTimeout: typeof PatchedSetTimeout }
		).setTimeout = PatchedSetTimeout;

		Land["__LAND_BACKGROUND_POLL_STATS__"] = (): {
			suppressedCount: number;

			recentlySuppressed: Array<string>;
		} => {
			return {
				recentlySuppressed: SuppressedRingBuffer.slice(),

				suppressedCount: Suppressed,
			};
		};
	}

	StripBackgroundPolling();
})();
