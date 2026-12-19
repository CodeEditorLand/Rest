// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Boot/Listeners.ts: the workbench's two global error listeners.
 *
 * @module Boot/Listeners
 *
 * ## Contract
 *
 * - Prepended to the module `vs/code/electron-browser/workbench/workbench.js` (mechanism: `Programs.rs` `Boot_Steps` `Find::Module`, `Place::Prepend`).
 * - `unhandledrejection`: records `performance.mark("land:error:rejection:" + Message.slice(0, 100))` for a truthy `e.reason`; ignores reasons whose message contains `Canceled`, `FileNotFound`, `No such file or directory`, or `Script error`, or whose `code` is `FileNotFound` (mechanism: early `return`).
 * - `error`: records `performance.mark("land:error:global:" + e.message.slice(0, 100))`; ignores an empty `e.message` or the exact string `"Script error."` (mechanism: early `return`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on `window` and `performance` and on `// @ts-nocheck`.
 * - Recording failures are swallowed by empty `catch` blocks; marks are truncated to 100 characters, so longer messages collide.
 * - The rejection filter matches substrings and `"Script error"` (no period), while the error filter matches `"Script error."` only.
 */

/** Records one performance mark per unhandled rejection that is not known workbench noise. */
window.addEventListener("unhandledrejection", (e: any) => {
	const Reason = e.reason;

	if (!Reason) return;

	const Message = String(Reason.message || Reason);

	if (
		Message.includes("Canceled") ||
		Message.includes("FileNotFound") ||
		(Reason.code && Reason.code === "FileNotFound") ||
		Message.includes("No such file or directory") ||
		Message.includes("Script error")
	) {
		return;
	}

	try {
		performance.mark("land:error:rejection:" + Message.slice(0, 100));
	} catch {}
});

/** Records one performance mark per uncaught error that is not `"Script error."`. */
window.addEventListener("error", (e: any) => {
	if (!e.message || e.message === "Script error.") return;

	try {
		performance.mark("land:error:global:" + e.message.slice(0, 100));
	} catch {}
});
