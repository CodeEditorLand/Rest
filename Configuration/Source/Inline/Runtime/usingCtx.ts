/**
 * # Element/Rest/Configuration/Source/Inline/Runtime/usingCtx.ts: the `using` declaration scope.
 *
 * ## Contract
 *
 * - `_usingCtx() -> UsingScope`: returns a fresh scope whose `u` registers resources and whose `d` disposes them in reverse registration order.
 * - `u(<Value>)`: ignores `null` and `undefined`; throws `TypeError("Object expected.")` for a non-object, non-function value, and `TypeError("Object not disposable.")` when `[Symbol.dispose]` is not a function.
 * - `d(<Error>?)`: disposes every registered resource and rethrows `<Error>` or the first disposal failure; a later disposal failure replaces the propagated error with `Error("An error was thrown while disposing.")` whose `cause` is that failure.
 * - MUST throw `Error("Symbol.dispose is not defined")` when `Symbol.dispose` is absent.
 *
 * ## Limits
 *
 * - Each scope owns only the resources registered through its own `u`; the registration list is not shared across scopes.
 * - A disposal failure discards the error it replaced except as the wrapper's `cause`.
 */

/** A resource that knows how to release itself. */
interface Disposable {

	/** Release the resource. */
	[Symbol.dispose]?: () => void;
}

/** The scope a `using` statement registers into. */
export interface UsingScope {

	/** Register one resource for disposal. */
	u: (value: Disposable | null | undefined) => void;

	/** Dispose everything registered, in reverse order. */
	d: (error?: unknown) => void;
}

/** Create a fresh `using` scope, throwing when `Symbol.dispose` is absent. */
export default function _usingCtx(): UsingScope {

	const Dispose = typeof Symbol !== "undefined" ? Symbol.dispose : undefined;

	if (!Dispose) {
		throw new Error("Symbol.dispose is not defined");
	}

	const Registered: Array<[UsingScope, Disposable]> = [];

	const Scope = function (this: UsingScope) {} as unknown as {
		new (): UsingScope;
	};

	const Prototype = Scope.prototype as UsingScope;

	Prototype.u = function (value: Disposable | null | undefined): void {
		if (value === null || value === undefined) {
			return;
		}

		if (typeof value !== "object" && typeof value !== "function") {
			throw new TypeError("Object expected.");
		}

		const Release = value[Dispose];

		if (typeof Release !== "function") {
			throw new TypeError("Object not disposable.");
		}

		Registered.push([Prototype, value]);
	};

	Prototype.d = function (error?: unknown): void {
		let Entry: [UsingScope, Disposable] | undefined;

		while ((Entry = Registered.pop())) {
			try {
				const Release = Entry[1][Dispose];

				if (Release) {
					Release.call(Entry[1]);
				}
			} catch (Inner) {
				error = error
					? new Error("An error was thrown while disposing.", {
							cause: Inner,
						})

					: Inner;
			}
		}

		if (error) {
			throw error;
		}
	};

	return new Scope();
}
