// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/MacTitlebarOffset.ts: toggles the fullscreen class that reclaims the macOS titlebar offset.
 *
 * @module Payload/MacTitlebarOffset
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_MAC_TITLEBAR_OFFSET__`.
 * - Toggles `body.land-fullscreen` on fullscreen changes.
 * - The macOS titlebar offset CSS (80px left reservation for the traffic lights, `flex-direction: row`, fullscreen reclaim) is the real `.css` asset `Rewrite/Style/MacTitlebarOffset.css`, emitted into the compiled tree by `Rewrite::Shapes::Payload::Apply::Files`, bundled into `workbench.css` by `Server::Stylesheet` and linked from `vs/workbench/browser/media/land-mac-titlebar-offset.css`; this program assembles no CSS at runtime.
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
	((): void => {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_MAC_TITLEBAR_OFFSET__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		// The stylesheet is gated behind `html.land-runtime` so browser unit
		// tests (which never run this payload) keep upstream's titlebar
		// layout rules.
		try {
			if (typeof document !== "undefined") {
				document.documentElement.classList.add("land-runtime");
			}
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

		const InstallStylesheet = (): void => {
			try {
				const Link = document.createElement("link");

				Link.rel = "stylesheet";

				Link.setAttribute("data-land-mac-titlebar-offset", "1");

				Link.href =
					Base() +
					"vs/workbench/browser/media/land-mac-titlebar-offset.css";

				(document.head ?? document.documentElement).appendChild(Link);
			} catch {}
		};

		InstallStylesheet();

		function Initialise(): void {
			((): void => {
				// True when the window is in any flavour of fullscreen:
				//   - HTML5 fullscreen API (Element.requestFullscreen).
				//   - CSS display-mode media query (browser-level chromeless).
				//   - macOS native fullscreen: WKWebView fills the entire
				//     screen including the area normally occupied by the menu
				//     bar. A 1-pixel slack accounts for sub-pixel rounding.
				const IsFullscreen = (): boolean => {
					if (document.fullscreenElement) return true;

					try {
						if (
							window.matchMedia?.("(display-mode: fullscreen)")
								?.matches
						) {
							return true;
						}
					} catch {
						// matchMedia not supported - fall through to dimension
						// heuristic.
					}

					const ScreenWidth =
						window.screen?.width ?? Number.POSITIVE_INFINITY;

					const ScreenHeight =
						window.screen?.height ?? Number.POSITIVE_INFINITY;

					return (
						window.outerHeight >= ScreenHeight - 1 &&
						window.outerWidth >= ScreenWidth - 1
					);
				};

				const Apply = (): void => {
					document.body?.classList.toggle(
						"land-fullscreen",

						IsFullscreen(),
					);
				};

				// Initial pass once `<body>` is mountable.
				Apply();

				// Resize covers macOS native fullscreen toggle (green button or
				// Cmd+Ctrl+F system-wide) - the window dimensions change as the
				// transition completes. Cheap: two int reads + compare.
				window.addEventListener("resize", Apply);

				// Fullscreen API event (e.g. `Element.requestFullscreen()` from
				// an extension webview or built-in find-widget pop-out).
				document.addEventListener("fullscreenchange", Apply);

				// `display-mode` media-query change covers the standalone PWA
				// transition path on environments that support it. Safe no-op
				// where unsupported.
				try {
					const MediaQuery = window.matchMedia?.(
						"(display-mode: fullscreen)",
					);

					if (
						MediaQuery &&
						typeof MediaQuery.addEventListener === "function"
					) {
						MediaQuery.addEventListener("change", Apply);
					} else if (
						MediaQuery &&
						typeof MediaQuery.addListener === "function"
					) {
						// Older WebKit fallback.
						MediaQuery.addListener(Apply);
					}
				} catch {
					// matchMedia listener attach can throw on very old WebViews -
					// initial Apply() plus resize listener are sufficient.
				}
			})();
		}

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", Initialise, {
				once: true,
			});
		} else {
			Initialise();
		}
	})();
})();
