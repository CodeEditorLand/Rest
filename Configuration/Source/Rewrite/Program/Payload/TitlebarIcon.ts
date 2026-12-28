// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/TitlebarIcon.ts: installs the theme-aware Land titlebar icon stylesheet.
 *
 * @module Payload/TitlebarIcon
 *
 * ## Contract
 *
 * - Prepended to every workbench entry module (`vs/code/browser/workbench/workbench.js`,
 *   `vs/code/electron-browser/workbench/workbench.js` and
 *   `vs/sessions/electron-browser/sessions.js`) by `Rewrite::Payload` with
 *   marker `__LAND_TITLEBAR_ICON__`.
 * - Injects one `<style data-land-titlebar-icon="1">` into the document head.
 *   Its rules override only `background-image` (and repeat/position/size) on
 *   the titlebar `.window-appicon:not(.codicon)` anchor:
 *   - `.monaco-workbench.vs-dark` and `.monaco-workbench.hc-black` (dark and
 *     high-contrast dark editor themes) use
 *     `titlebar-application-icon-dark.svg`: the Land logo on a rounded white
 *     plate.
 *   - `.monaco-workbench.vs` and `.monaco-workbench.hc-light` (light and
 *     high-contrast light editor themes) use
 *     `titlebar-application-icon-light.svg`: the Land logo on a rounded black
 *     plate.
 * - The asset base is read at install time from `globalThis._VSCODE_FILE_ROOT`
 *   (Sky and the workbench loader point it at `/Static/Application/` or the
 *   active `/RestBundle/<variant>/` mount), falling back to
 *   `${location.origin}/Static/Application/`.
 * - The theme-prefixed selectors carry one more class than upstream's
 *   `.monaco-workbench .part.titlebar ... .window-appicon:not(.codicon)` rule,
 *   so the override wins even though `titlebarPart.js` injects its inlined
 *   stylesheet later in the document.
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

	const Selector =
		".monaco-workbench .part.titlebar > .titlebar-container > .titlebar-left > .window-appicon:not(.codicon)";

	const Suffix = Selector.slice(".monaco-workbench ".length);

	const Base = (): string => {
		try {
			const Root = (globalThis as any)._VSCODE_FILE_ROOT;

			if (typeof Root === "string" && Root.length > 0) {
				return Root.endsWith("/") ? Root : Root + "/";
			}
		} catch {}

		return window.location.origin + "/Static/Application/";
	};

	const Rule = (Theme: string, File: string): string =>
		".monaco-workbench." +
		Theme +
		" " +
		Suffix +
		" {\n" +
		'  background-image: url("' +
		Base() +
		"vs/workbench/browser/media/" +
		File +
		'");\n' +
		"  background-repeat: no-repeat;\n" +
		"  background-position: center center;\n" +
		"  background-size: 16px;\n" +
		"}";

	const Install = (): void => {
		try {
			const Style = document.createElement("style");

			Style.setAttribute("data-land-titlebar-icon", "1");

			Style.textContent = [
				Rule("vs-dark", "titlebar-application-icon-dark.svg"),

				Rule("hc-black", "titlebar-application-icon-dark.svg"),

				Rule("vs", "titlebar-application-icon-light.svg"),

				Rule("hc-light", "titlebar-application-icon-light.svg"),
			].join("\n");

			(document.head ?? document.documentElement).appendChild(Style);
		} catch {}
	};

	if (document.readyState === "loading") {
		document.addEventListener("DOMContentLoaded", Install, { once: true });
	} else {
		Install();
	}
})();
