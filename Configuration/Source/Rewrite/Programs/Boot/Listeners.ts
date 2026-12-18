// @ts-nocheck
/**
 * Listeners - the workbench's two global error listeners.
 *
 * Prepended to `code/electron-browser/workbench/workbench.js`: a rejected
 * promise or an uncaught error that reaches the window is recorded as a
 * `performance.mark`, with the noise the workbench itself throws ignored.
 */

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

window.addEventListener("error", (e: any) => {
	if (!e.message || e.message === "Script error.") return;

	try {
		performance.mark("land:error:global:" + e.message.slice(0, 100));
	} catch {}
});
