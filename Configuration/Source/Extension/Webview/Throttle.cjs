"use strict";

// Build-time replacement for the `lodash.throttle` devDependency the pinned
// `markdown-language-features/preview-src/index.ts` imports. Upstream's
// `esbuild.webview.mts` bundles the installed package into `media/index.js`;
// Land's pnpm workspace does not install that devDependency, so the webview
// build aliases the exact module specifier to this file instead of leaving a
// bare `__require("lodash.throttle")` in the browser bundle.
//
// The preview calls `throttle(callback, wait)` with the default leading and
// trailing edges. The full option surface (`leading`, `trailing`, `cancel`,
// `flush`) is kept so the shim behaves like the package it replaces.

/// Create a throttled wrapper that invokes `Callback` at most once per `Wait`
/// milliseconds, on the leading edge, the trailing edge, or both.
function Throttle(Callback, Wait, Options) {
	let Timer = null;
	let LastCallTime = 0;
	let LastInvokeTime = 0;
	let PendingArguments = null;
	let PendingThis = null;
	let Result;

	Wait = Number(Wait) || 0;

	const Leading = !Options || Options.leading !== false;
	const Trailing = !Options || Options.trailing !== false;

	function Invoke(Time) {
		LastInvokeTime = Time;

		const Arguments = PendingArguments;
		const Context = PendingThis;

		PendingArguments = null;
		PendingThis = null;
		Result = Callback.apply(Context, Arguments);

		return Result;
	}

	function ShouldInvoke(Time) {
		if (LastCallTime === 0) {
			return true;
		}

		const SinceLastCall = Time - LastCallTime;

		return (
			SinceLastCall >= Wait ||
			SinceLastCall < 0 ||
			Time - LastInvokeTime >= Wait
		);
	}

	function OnTimer() {
		Timer = null;

		const Time = Date.now();

		if (ShouldInvoke(Time)) {
			LastCallTime = Time;

			if (PendingArguments && Trailing) {
				Invoke(Time);
			} else {
				PendingArguments = null;
				PendingThis = null;
			}

			return;
		}

		const Remaining = Math.min(
			Wait - (Time - LastCallTime),
			Wait - (Time - LastInvokeTime),
		);

		Timer = setTimeout(OnTimer, Math.max(0, Remaining));
	}

	function Throttled(...Arguments) {
		const Time = Date.now();
		const First = LastCallTime === 0;

		PendingArguments = Arguments;
		PendingThis = this;

		if (ShouldInvoke(Time)) {
			if (Timer !== null) {
				clearTimeout(Timer);
				Timer = null;
			}

			LastCallTime = Time;

			if (First && !Leading) {
				Timer = setTimeout(OnTimer, Wait);

				return Result;
			}

			return Invoke(Time);
		}

		if (Timer === null) {
			const Remaining = Math.min(
				Wait - (Time - LastCallTime),
				Wait - (Time - LastInvokeTime),
			);

			Timer = setTimeout(OnTimer, Math.max(0, Remaining));
		}

		return Result;
	}

	Throttled.cancel = function Cancel() {
		if (Timer !== null) {
			clearTimeout(Timer);
			Timer = null;
		}

		LastCallTime = 0;
		LastInvokeTime = 0;
		PendingArguments = null;
		PendingThis = null;
	};

	Throttled.flush = function Flush() {
		if (Timer === null) {
			return Result;
		}

		clearTimeout(Timer);
		Timer = null;

		if (PendingArguments) {
			return Invoke(Date.now());
		}

		return Result;
	};

	return Throttled;
}

module.exports = Throttle;
