// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/TitlebarIcon.ts: loads the theme-aware Land titlebar icon stylesheet.
 *
 * @module Payload/TitlebarIcon
 *
 * ## Contract
 *
 * - Prepended to every workbench entry module (`vs/code/browser/workbench/workbench.js`,
 *   `vs/code/electron-browser/workbench/workbench.js` and
 *   `vs/sessions/electron-browser/sessions.js`) by `Rewrite::Payload` with
 *   marker `__LAND_TITLEBAR_ICON__`.
 * - Appends one `<link rel="stylesheet" data-land-titlebar-icon="1">` pointing
 *   at `vs/workbench/browser/media/titlebar-application-icon.css`. The sheet
 *   itself is a real CSS asset (`Rewrite/Program/Icon/TitlebarIcon.css`) that
 *   Rest emits into the compiled tree, bundles through `Server::Stylesheet`
 *   and copies into Rest bundles; no CSS rules are assembled in this program.
 * - The asset base is read at install time from `globalThis._VSCODE_FILE_ROOT`
 *   (Sky and the workbench loader point it at `/Static/Application/` or the
 *   active `/RestBundle/<variant>/` mount), falling back to
 *   `${location.origin}/Static/Application/`.
 * - Idempotent at runtime through its own window flag; the build-time marker
 *   guards a second injection.
 * - Does not touch `-webkit-app-region`/`app-region`, `data-tauri-drag-region`,
 *   the anchor geometry or the drag-region selectors, so the titlebar anchor
 *   stays draggable.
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

	const Marker = "__LAND_TITLEBAR_ICON__";

	const Land = window as unknown as Record<string, unknown>;

	if (Land[Marker]) return;

	Land[Marker] = true;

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

			Link.setAttribute("data-land-titlebar-icon", "1");

			Link.href =
				Base() +
				"vs/workbench/browser/media/titlebar-application-icon.css";

			(document.head ?? document.documentElement).appendChild(Link);
		} catch {}
	};

	if (document.readyState === "loading") {
		document.addEventListener("DOMContentLoaded", Install, { once: true });
	} else {
		Install();
	}
})();
