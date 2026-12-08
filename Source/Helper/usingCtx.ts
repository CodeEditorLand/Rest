/**
 * usingCtx - the `using` declaration scope.
 *
 * Collects the resources a `using` statement registers and disposes them in
 * reverse order, folding any disposal error into the one already propagating.
 */
export default function _usingCtx() {
	var f = typeof Symbol !== "undefined" ? Symbol.dispose : undefined;

	if (!f) {
		throw new Error("Symbol.dispose is not defined");
	}

	var e = function () {
			this._ = null;
		},
		r = [];

	e.prototype.u = function (value) {
		if (value !== null && value !== undefined) {
			if (typeof value !== "object" && typeof value !== "function") {
				throw new TypeError("Object expected.");
			}

			var dispose;

			if (f) {
				dispose = value[f];
			}

			if (typeof dispose !== "function") {
				throw new TypeError("Object not disposable.");
			}

			r.push([this, value]);
		}
	};

	e.prototype.d = function (error) {
		var entry;

		while ((entry = r.pop())) {
			try {
				entry[1][f]();
			} catch (inner) {
				error = error
					? new Error("An error was thrown while disposing.", {
							cause: inner,
						})
					: inner;
			}
		}

		if (error) {
			throw error;
		}
	};

	return new e();
}
