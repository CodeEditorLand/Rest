// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/WorkbenchInteractivity.ts: loads the Land workbench interactivity stylesheet.
 *
 * @module Payload/WorkbenchInteractivity
 *
 * ## Contract
 *
 * - Prepended to every workbench entry module (`vs/code/browser/workbench/workbench.js`,
 *   `vs/code/electron-browser/workbench/workbench.js` and
 *   `vs/sessions/electron-browser/sessions.js`) by `Rewrite::Payload` with
 *   marker `__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__`.
 * - Appends one `<link rel="stylesheet" data-land-workbench-interactivity="1">`
 *   pointing at `vs/workbench/browser/media/land-workbench-interactivity.css`.
 *   The sheet itself is a real CSS asset (`Rewrite/Style/WorkbenchInteractivity.css`)
 *   that Rest emits into the compiled tree, bundles through `Server::Stylesheet`
 *   and copies into Rest bundles; no CSS rules are assembled in this program.
 * - The asset base is read at install time from `globalThis._VSCODE_FILE_ROOT`
 *   (Sky and the workbench loader point it at `/Static/Application/` or the
 *   active `/RestBundle/<variant>/` mount), falling back to
 *   `${location.origin}/Static/Application/`.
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
	if (typeof window === "undefined" || typeof document === "undefined") {
		return;
	}

	const Marker = "__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__";

	const Land = window as unknown as Record<string, unknown>;

	if (Land[Marker]) return;

	Land[Marker] = true;

	// The stylesheet is gated behind `html.land-runtime` so browser unit tests
	// (which never run this payload) see upstream's own pointer-events and
	// transition rules instead of these Tauri-runtime overrides.
	try {
		document.documentElement.classList.add("land-runtime");
	} catch {}

	const Base = (): string => {
		try {
			const Root = (globalThis as any)._VSCODE_FILE_ROOT;

			if (typeof Root === "string" && Root.length > 0) {
				return Root.endsWith("/") ? Root : Root + "/";
			}
		} catch {}

		return window.location.origin + "/Static/Application/";
	};

	const Install = (): void => {
		try {
			const Link = document.createElement("link");

			Link.rel = "stylesheet";

			Link.setAttribute("data-land-workbench-interactivity", "1");

			Link.href =
				Base() +
				"vs/workbench/browser/media/land-workbench-interactivity.css";

			(document.head ?? document.documentElement).appendChild(Link);
		} catch {}
	};

	if (document.readyState === "loading") {
		document.addEventListener("DOMContentLoaded", Install, { once: true });
	} else {
		Install();
	}
})();
