/**
 * usingCtx - the `using` declaration scope.
 *
 * Collects the resources a `using` statement registers and disposes them in
 * reverse order, folding any disposal error into the one already propagating.
 */

/** A resource that knows how to release itself. */
interface Disposable {

	[Symbol.dispose]?: () => void;
}

/** The scope a `using` statement registers into. */
export interface UsingScope {

	/** Register one resource for disposal. */
	u: (value: Disposable | null | undefined) => void;

	/** Dispose everything registered, in reverse order. */
	d: (error?: unknown) => void;
}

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
