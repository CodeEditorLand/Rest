// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/EagerExtensionActivation.ts: calls `IExtensionService.activateByEvent` for `onStartupFinished` and `*` once `__CEL_SERVICES__` is ready.
 *
 * @module Payload/EagerExtensionActivation
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_EAGER_EXTENSION_ACTIVATION__`.
 * - Calls `IExtensionService.activateByEvent` for `onStartupFinished` and `*` once `__CEL_SERVICES__` is ready (`cel:services-ready` or immediate).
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

	interface ExtensionService {
		activateByEvent: (Event: string) => Promise<unknown>;
	}

	interface CelServices {
		Extension?: ExtensionService | null;

		invokeFunction: (
			Callback: (Accessor: ServicesAccessor) => void,
		) => void;
	}

	// Module-level so the activation events fire exactly once regardless of
	// how the immediate check and the `cel:services-ready` listener race.
	let Fired = false;

	((): void => {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_EAGER_EXTENSION_ACTIVATION__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		function FireOnce(): void {
			if (Fired) return;

			if (
				((): boolean => {
					try {
						const Services = Land["__CEL_SERVICES__"] as
							CelServices | undefined;

						if (
							!Services ||
							typeof Services.invokeFunction !== "function"
						) {
							return false;
						}

						let ExtSvc: ExtensionService | null = null;

						// `CELExposeAccessor` exposes the live `IExtensionService`
						// directly under `__CEL_SERVICES__.Extension`; the
						// `__CEL_BRANDS__` lookup is the legacy path for a shell
						// that only publishes service identifiers.
						ExtSvc = Services.Extension ?? null;

						if (!ExtSvc) {
							Services.invokeFunction(
								(Accessor: ServicesAccessor) => {
									try {
										const Brands = Land[
											"__CEL_BRANDS__"
										] as
											Record<string, unknown> | undefined;

										if (
											Brands &&
											Brands["IExtensionService"]
										) {
											ExtSvc =
												Accessor.get<ExtensionService>(
													Brands["IExtensionService"],
												);
										}
									} catch {
										/* ignore */
									}
								},
							);
						}

						if (
							!ExtSvc ||
							typeof (ExtSvc as ExtensionService)
								.activateByEvent !== "function"
						) {
							return false;
						}

						let FireCount = 0;

						for (const EventName of ["onStartupFinished", "*"]) {
							try {
								const Result = (
									ExtSvc as ExtensionService
								).activateByEvent(EventName);

								if (
									Result &&
									typeof (Result as Promise<unknown>).then ===
										"function"
								) {
									(Result as Promise<unknown>).catch(
										(_Error: unknown) => {
											_CELLog(
												`[LandFix:EagerActivation] activateByEvent ${EventName} rejected: ${String(_Error)}`,
											);
										},
									);
								}

								FireCount++;
							} catch (Error) {
								_CELLog(
									`[LandFix:EagerActivation] activateByEvent ${EventName} threw: ${String(Error)}`,
								);
							}
						}

						if (FireCount > 0) {
							_CELLog(
								`[LandFix:EagerActivation] fired ${FireCount} activation event(s) eagerly`,
							);

							return true;
						}

						return false;
					} catch (Error) {
						_CELLog(
							`[LandFix:EagerActivation] FireActivationEvents failed: ${String(Error)}`,
						);

						return false;
					}
				})()
			) {
				Fired = true;
			}
		}

		// `ExposeAccessor` dispatches `cel:services-ready` on `window` once
		// `__CEL_SERVICES__` is populated. Listen for that instead of
		// polling; the immediate check below covers the case where the
		// event already fired before this polyfill ran.
		if (Land["__CEL_SERVICES__"]) {
			FireOnce();
		}

		if (!Fired) {
			window.addEventListener(
				"cel:services-ready",

				() => {
					FireOnce();
				},

				{ once: true },
			);
		}
	})();
})();
