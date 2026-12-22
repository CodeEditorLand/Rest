// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/WorkbenchPaintPrime.ts: reads `offsetHeight` on every workbench part at boot and on the first pointerdown inside each part to commit the layer to WKWebView's compositor.
 *
 * @module Payload/WorkbenchPaintPrime
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_WORKBENCH_PAINT_PRIME_V2__`.
 * - Reads `offsetHeight` on every workbench part at boot and on the first pointerdown inside each part to commit the layer to WKWebView's compositor.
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
	// Marker bumped to V2 so an already-injected V1 body in
	// workbench.js doesn't trip `InjectWorkbenchPaintPrime`'s
	// idempotency check and skip the rewrite. The V1 body bound
	// `keydown` and `focus` capture-phase listeners that triggered a
	// synchronous layout flush on every keystroke and broke Monaco's
	// textarea input on WKWebView. The V2 body keeps only the
	// pointer-down handler.
	function WorkbenchPaintPrime(): void {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_WORKBENCH_PAINT_PRIME_V2__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		const PartSelectors: Array<string> = [
			".monaco-workbench .activitybar",

			".monaco-workbench .sidebar",

			".monaco-workbench .auxiliarybar",

			".monaco-workbench .panel",

			".monaco-workbench .editor",

			".monaco-workbench .titlebar",

			".monaco-workbench .statusbar",

			".monaco-workbench .banner",

			".monaco-workbench .part",

			".monaco-workbench .composite",
		];

		const Primed = new WeakSet<Element>();

		function PrimeElement(Element: Element | null | undefined): void {
			if (!Element || Primed.has(Element)) return;

			Primed.add(Element);

			void (Element as HTMLElement).offsetHeight;

			try {
				Element.getBoundingClientRect();
			} catch {
				/* ignore */
			}
		}

		function PrimeAllParts(): void {
			for (const Selector of PartSelectors) {
				const Nodes = document.querySelectorAll(Selector);

				for (const Node of Array.from(Nodes)) {
					PrimeElement(Node);
				}
			}
		}

		function Install(): void {
			PrimeAllParts();

			setTimeout(PrimeAllParts, 200);

			setTimeout(PrimeAllParts, 800);

			// Prime on the FIRST pointer interaction with each part, then
			// the listener auto-disposes so Monaco's per-keystroke input
			// path never races a synchronous layout flush.
			//
			// The previous version of this Install also bound `keydown`
			// + `focus` in *capture* phase. WKWebView's single-threaded
			// JS engine is unusually sensitive to capture-phase listeners
			// that touch layout (`getBoundingClientRect`, `offsetHeight`):
			// each keystroke would re-run `FindPartAncestor` + a forced
			// reflow before the event bubbled to Monaco's `<textarea
			// class="inputarea">`, and the textarea's `oninput` queue
			// could drop the keystroke entirely. Removing those two
			// listeners lets keystrokes reach Monaco unimpeded; the
			// pointer-only handler below still primes paint on first
			// click for every part, which was the original goal.
			document.addEventListener(
				"pointerdown",

				(Event: Event): void => {
					const Part = ((
						Target: EventTarget | null,
					): Element | null => {
						let Cursor = Target as Element | null;

						while (Cursor && Cursor !== document.body) {
							if (Cursor.classList) {
								if (
									Cursor.classList.contains("part") ||
									Cursor.classList.contains("composite") ||
									Cursor.classList.contains("activitybar") ||
									Cursor.classList.contains("sidebar") ||
									Cursor.classList.contains("auxiliarybar") ||
									Cursor.classList.contains("panel") ||
									Cursor.classList.contains("pane") ||
									Cursor.classList.contains("editor")
								) {
									return Cursor;
								}
							}

							Cursor = Cursor.parentElement;
						}

						return null;
					})(Event.target);

					if (Part) PrimeElement(Part);
				},

				{
					capture: true,
					once: false,
					passive: true,
				},
			);
		}

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", Install, {
				once: true,
			});
		} else {
			Install();
		}
	}

	WorkbenchPaintPrime();
})();
