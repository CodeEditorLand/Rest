// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/EagerLifecyclePhase.ts: drives `ILifecycleService.phase` to Eventually.
 *
 * @module Payload/EagerLifecyclePhase
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_EAGER_LIFECYCLE_PHASE__`.
 * - Drives `ILifecycleService.phase` to Eventually (4) at DOM ready through `__CEL_SERVICES__` / `__CEL_BRANDS__` and retries every 200 ms up to 3 s.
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

	interface ServicesAccessor {
		get<T = unknown>(Identifier: unknown): T;
	}

	interface LifecycleService {
		phase: number;
	}

	interface CelServices {
		Lifecycle?: LifecycleService | null;

		invokeFunction: (
			Callback: (Accessor: ServicesAccessor) => void,
		) => void;
	}

	((): void => {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_EAGER_LIFECYCLE_PHASE__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		function AdvancePhase(): boolean {
			try {
				const Services = Land["__CEL_SERVICES__"] as
					| CelServices
					| undefined;

				if (
					!Services ||
					typeof Services.invokeFunction !== "function"
				) {
					return false;
				}

				let Lifecycle: LifecycleService | null = null;

				// `CELExposeAccessor` exposes the live `ILifecycleService`
				// directly under `__CEL_SERVICES__.Lifecycle`; the
				// `__CEL_BRANDS__` lookup is the legacy path for a shell that
				// only publishes service identifiers.
				Lifecycle = Services.Lifecycle ?? null;

				if (!Lifecycle) {
					Services.invokeFunction((Accessor: ServicesAccessor) => {
						try {
							const Brands = Land["__CEL_BRANDS__"] as
								| Record<string, unknown>
								| undefined;

							if (Brands && Brands["ILifecycleService"]) {
								Lifecycle = Accessor.get<LifecycleService>(
									Brands["ILifecycleService"],
								);
							}
						} catch {
							/* ignore */
						}
					});
				}

				if (!Lifecycle) return false;

				try {
					const ServiceReference = Lifecycle as LifecycleService;

					if (
						typeof ServiceReference.phase !== "undefined" &&
						ServiceReference.phase < 4
					) {
						ServiceReference.phase = 4;

						_CELLog(
							"[LandFix:Lifecycle] phase advanced eagerly to Eventually",
						);

						return true;
					}
				} catch (Error) {
					_CELLog(
						`[LandFix:Lifecycle] phase setter rejected: ${String(Error)}`,
					);
				}

				return false;
			} catch (Error) {
				_CELLog(`[LandFix:Lifecycle] advance failed: ${String(Error)}`);

				return false;
			}
		}

		function ScheduleAdvance(): void {
			setTimeout(() => {
				if (!AdvancePhase()) {
					let Attempts = 0;

					const Interval = setInterval(() => {
						Attempts++;

						if (AdvancePhase() || Attempts > 14) {
							clearInterval(Interval);
						}
					}, 200);
				}
			}, 100);
		}

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", ScheduleAdvance, {
				once: true,
			});
		} else {
			ScheduleAdvance();
		}
	})();
})();
