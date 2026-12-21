/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/Tauri.ts: one accessor for Tauri's `invoke`.
 *
 * @module Rewrite/Polyfill/Tauri
 *
 * ## Contract
 *
 * - `TauriInvoke() -> InvokeFn | undefined`: returns the first function found among `__TAURI_INTERNALS__.invoke`, `__TAURI__.core.invoke`, `__TAURI__.invoke` and `TAURI.invoke`, or `undefined` when `window` is absent or none is a function.
 * - `Invoke(<Command>, <Args>?) -> Promise<T>`: calls `<Command>` with `<Args>`, or wraps a `prefix:method` command as `MountainIPCInvoke({ method: <Command>, params: <Args> })`.
 * - `InvokeMountain(<Method>, <Parameters>) -> Promise<T>`: calls `MountainIPCInvoke({ method: <Method>, params: <Parameters> })`.
 * - Refuses to invoke without a Tauri runtime: throws `Error("Tauri invoke not available for command: <Command>")` or `Error("Tauri invoke not available for method: <Method>")` (mechanism: the `TauriInvoke()` check).
 *
 * ## Limits
 *
 * - `Invoke` passes `<Args>` through unchanged: as the argument object for a direct command, as `params` for a Mountain wire.
 */

/** A Tauri invoke function: command name plus optional arguments. */
type InvokeFn = (Command: string, Args?: unknown) => Promise<unknown>;

/** The live Tauri invoke function, or undefined outside Tauri. */
export function TauriInvoke(): InvokeFn | undefined {

	if (typeof window === "undefined") return undefined;

	const Internals = (
		window as unknown as {
			__TAURI_INTERNALS__?: { invoke?: InvokeFn };
		}
	).__TAURI_INTERNALS__;

	const Invoke =
		Internals?.invoke ??
		window.__TAURI__?.core?.invoke ??
		window.__TAURI__?.invoke ??
		window.TAURI?.invoke;

	return typeof Invoke === "function" ? (Invoke as InvokeFn) : undefined;
}

/**
 * Invoke a Tauri command (or a `prefix:method` Mountain wire through
 * `MountainIPCInvoke`).
 */
export async function Invoke<T>(
	Command: string,

	Args: unknown = {},
): Promise<T> {

	const Call = TauriInvoke();

	if (!Call) {
		throw new Error(`Tauri invoke not available for command: ${Command}`);
	}

	if (Command.includes(":")) {
		return (await Call("MountainIPCInvoke", {
			method: Command,
			params: Args,
		})) as T;
	}

	return (await Call(Command, Args)) as T;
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
