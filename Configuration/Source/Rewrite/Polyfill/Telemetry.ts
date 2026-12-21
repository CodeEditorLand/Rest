/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/Telemetry.ts: the polyfill telemetry hook.
 *
 * ## Contract
 *
 * - Installs `globalThis.__LAND_POLYFILL_TELEMETRY__` with `On` and `Set`; the module exports nothing.
 * - `On(<Category>, <Error>, <Detail>?)`: forwards to the handler registered by `Set`; a no-op until one is registered, and a throwing handler is swallowed.
 * - `Set(<Handler>)`: replaces the handler.
 * - `<Category>` is a low-cardinality label (`ipc.fire-and-forget`, `ipc.event.listener`, `polyfill.install`, `polyfill.fallback`, ...) so spans can group them; high-cardinality identifiers go in `<Detail>`.
 *
 * ## Limits
 *
 * - No import dependency on the telemetry bridge (which loads later, in Sky): the hook is inert until the OTLP bridge calls `Set`.
 * - A handler that throws is ignored; the failure is not reported anywhere else.
 */

/** The hook installed on `globalThis`. */
interface PolyfillTelemetry {

	/** Report one silently caught failure under a low-cardinality category. */
	readonly On: (
		Category: string,

		Error: unknown,

		Detail?: Record<string, unknown>,
	) => void;

	/** Install the handler `On` forwards to. */
	readonly Set: (
		Handler: (
			Category: string,

			Error: unknown,

			Detail?: Record<string, unknown>,
		) => void,
	) => void;
}

/** Install the hook on `globalThis` with no handler until `Set` is called. */
(() => {
	let Handler:
		| ((
				Category: string,

				Error: unknown,

				Detail?: Record<string, unknown>,
		  ) => void)

		| null = null;

	const Telemetry: PolyfillTelemetry = {
		On(Category, Error, Detail) {
			if (Handler === null) return;

			try {
				Handler(Category, Error, Detail);
			} catch {
				// A broken handler must not turn a silent failure into a
				// louder one - swallow and move on.
			}
		},
		Set(NewHandler) {
			Handler = NewHandler;
		},
	};

	if (typeof globalThis !== "undefined") {
		(
			globalThis as { __LAND_POLYFILL_TELEMETRY__?: PolyfillTelemetry }
		).__LAND_POLYFILL_TELEMETRY__ = Telemetry;
	}

	return Telemetry;
})();

export {};
