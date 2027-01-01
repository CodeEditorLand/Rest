/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/Tauri.ts: one accessor for Tauri's `invoke`.
 *
 * @module Rewrite/Polyfill/Tauri
 *
 * ## Contract
 *
 * - `TauriInvoke() -> InvokeFunction | undefined`: returns the first function found among `__TAURI_INTERNALS__.invoke`, `__TAURI__.core.invoke`, `__TAURI__.invoke` and `TAURI.invoke`, or `undefined` when `window` is absent or none is a function.
 * - `Invoke(<Command>, <Args>?) -> Promise<T>`: calls `<Command>` with `<Args>`, or wraps a `prefix:method` command as `MountainIPCInvoke({ method: <Command>, params: <Args> })`.
 * - `InvokeMountain(<Method>, <Parameters>) -> Promise<T>`: calls `MountainIPCInvoke({ method: <Method>, params: <Parameters> })`.
 * - `TauriEventListen(<Event>, <Handler>) -> Promise<() => void>`: subscribes to one Tauri event through `__TAURI__.event.listen` when the global API is present, else through `__TAURI_INTERNALS__.transformCallback` plus `plugin:event|listen`; resolves with an unlisten function.
 * - Refuses to invoke without a Tauri runtime: throws `Error("Tauri invoke not available for command: <Command>")` or `Error("Tauri invoke not available for method: <Method>")` (mechanism: the `TauriInvoke()` check).
 * - Refuses an event subscription without a Tauri event bridge: rejects with `Error("Tauri event listen not available for event: <Event>")` (mechanism: the `TauriEventListen()` availability check).
 *
 * ## Limits
 *
 * - `Invoke` passes `<Args>` through unchanged: as the argument object for a direct command, as `params` for a Mountain wire. A missing `<Args>` becomes `[]` for a Mountain wire so no-argument handlers receive an empty positional list.
 * - `TauriEventListen` delivers only the event payload; Tauri event metadata (id, window label) is not exposed.
 */

/** A Tauri invoke function: command name plus optional arguments. */
type InvokeFunction = (Command: string, Args?: unknown) => Promise<unknown>;

/** A Tauri event object: the emitted payload is the only field this shim reads. */
interface TauriEvent {
	/** Payload passed to the Tauri event handler. */
	payload?: unknown;
}

/** The Tauri internals object exposed to the webview. */
interface TauriInternals {
	/** Invoke one Tauri command. */
	invoke?: InvokeFunction;

	/** Register a callback and return the id the host calls. */
	transformCallback?: (
		Callback: (Payload: unknown) => void,

		Once?: boolean,
	) => number;
}

/** The global Tauri object exposed when `withGlobalTauri` is enabled. */
interface TauriGlobal {
	/** Direct invoke on the global object. */
	invoke?: InvokeFunction;

	/** Core namespace carrying `invoke`. */
	core?: { invoke?: InvokeFunction };

	/** Event namespace carrying `listen`. */
	event?: {
		/** Subscribe to one event and resolve with its unlisten function. */
		listen?: (
			Event: string,

			Handler: (Event: TauriEvent) => void,
		) => Promise<() => void>;
	};
}

/** The live Tauri invoke function, or undefined outside Tauri. */
export function TauriInvoke(): InvokeFunction | undefined {
	if (typeof window === "undefined") return undefined;

	const Global = window as unknown as {
		__TAURI_INTERNALS__?: TauriInternals;

		__TAURI__?: TauriGlobal;

		TAURI?: TauriGlobal;
	};

	const Invoke =
		Global.__TAURI_INTERNALS__?.invoke ??
		Global.__TAURI__?.core?.invoke ??
		Global.__TAURI__?.invoke ??
		Global.TAURI?.invoke;

	return typeof Invoke === "function"
		? (Invoke as InvokeFunction)
		: undefined;
}

/**
 * Invoke a Tauri command (or a `prefix:method` Mountain wire through
 * `MountainIPCInvoke`).
 */
export async function Invoke<T>(
	Command: string,

	Args?: unknown,
): Promise<T> {
	const Call = TauriInvoke();

	if (!Call) {
		throw new Error(`Tauri invoke not available for command: ${Command}`);
	}

	if (Command.includes(":")) {
		return (await Call("MountainIPCInvoke", {
			method: Command,
			params: Args === undefined ? [] : Args,
		})) as T;
	}

	return (await Call(Command, Args === undefined ? {} : Args)) as T;
}

/** Invoke one Mountain method with its positional parameter array. */
export async function InvokeMountain<T>(
	Method: string,

	Parameters: unknown[],
): Promise<T> {
	const Call = TauriInvoke();

	if (!Call) {
		throw new Error(`Tauri invoke not available for method: ${Method}`);
	}

	return (await Call("MountainIPCInvoke", {
		method: Method,
		params: Parameters,
	})) as T;
}

/**
 * Subscribe to one Tauri event and resolve with an unlisten function.
 *
 * Tauri v2 hides the event API behind `__TAURI__.event.listen` only when
 * `withGlobalTauri` is enabled; the production Mountain window disables it.
 * The fallback is the same `plugin:event|listen` command `@tauri-apps/api/event`
 * uses, with the callback registered through `__TAURI_INTERNALS__.transformCallback`.
 */
export function TauriEventListen(
	Event: string,

	Handler: (Payload: unknown) => void,
): Promise<() => void> {
	if (typeof window === "undefined") {
		return Promise.reject(
			new Error(`Tauri event listen not available for event: ${Event}`),
		);
	}

	const Global = window as unknown as {
		__TAURI_INTERNALS__?: TauriInternals;

		__TAURI__?: TauriGlobal;

		__TAURI_EVENT_PLUGIN_INTERNALS__?: {
			unregisterListener?: (Event: string, EventID: number) => void;
		};
	};

	const Listen = Global.__TAURI__?.event?.listen;

	if (typeof Listen === "function") {
		return Promise.resolve()
			.then(() =>
				Listen(Event, (TauriEvent) => Handler(TauriEvent?.payload)),
			)
			.then((Unlisten) =>
				typeof Unlisten === "function" ? Unlisten : () => {},
			);
	}

	const Call = TauriInvoke();

	const Internals = Global.__TAURI_INTERNALS__;

	const Transform = Internals?.transformCallback;

	if (typeof Call !== "function" || typeof Transform !== "function") {
		return Promise.reject(
			new Error(`Tauri event listen not available for event: ${Event}`),
		);
	}

	return Call("plugin:event|listen", {
		event: Event,
		handler: Transform.call(
			Internals,

			(Raw: unknown) => {
				Handler(
					Raw !== null && typeof Raw === "object" && "payload" in Raw
						? (Raw as TauriEvent).payload
						: undefined,
				);
			},

			false,
		),
		target: { kind: "Any" },
	}).then((EventID) => {
		return () => {
			try {
				Global.__TAURI_EVENT_PLUGIN_INTERNALS__?.unregisterListener?.(
					Event,

					EventID as number,
				);
			} catch {
				// The event plugin may be torn down before the unlisten runs.
			}

			void Call("plugin:event|unlisten", {
				event: Event,
				eventId: EventID,
			}).catch(() => {});
		};
	});
}
