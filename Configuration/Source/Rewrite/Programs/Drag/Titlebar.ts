// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Drag/Titlebar.ts: stamps the Tauri drag region on the workbench titlebar.
 *
 * @module Drag/Titlebar
 *
 * ## Contract
 *
 * - Prepended to `vs/workbench/browser/parts/titlebar/titlebarPart.js` and
 *   `vs/sessions/browser/parts/titlebarPart.js` (mechanism: `Programs.rs`
 *   `Drag_Steps` `Find::Module`, `Place::Prepend`).
 * - Marks `performance.mark("land:titlebar:drag")` once per document and
 *   stamps `data-tauri-drag-region` on every `.titlebar-drag-region` element
 *   present at start or added later (mechanism: `MutationObserver` on
 *   `document`).
 * - Stamps only in a DOM document with `MutationObserver`; the program is a
 *   no-op elsewhere.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `document`, `performance`,
 *   `MutationObserver` and `globalThis` globals and on `// @ts-nocheck`.
 * - The attribute is stamped only on `.titlebar-drag-region` elements; the
 *   workbench keeps the rest of the titlebar (menubar, command center,
 *   toolbars) above the drag region in paint order, so only empty titlebar
 *   space drags the window.
 * - Tauri's window plugin owns the drag itself (`plugin:window|start_dragging`
 *   and macOS double-click maximize) and the capability must allow
 *   `core:window:allow-start-dragging`; this program only marks the region.
 *
 * Because: WKWebView ignores Electron's `-webkit-app-region: drag` CSS the
 * workbench titlebar relies on, and Tauri drags from
 * `data-tauri-drag-region` instead.
 */

if (!(globalThis as any).__LAND_TITLEBAR_DRAG_REGION__) {

	(globalThis as any).__LAND_TITLEBAR_DRAG_REGION__ = true;

	try {
		performance.mark("land:titlebar:drag");
	} catch {}

	if (
		typeof document !== "undefined" &&
		typeof MutationObserver !== "undefined"
	) {
		const Attribute = "data-tauri-drag-region";

		const Selector = ".titlebar-drag-region";

		/** Stamps one element and its `.titlebar-drag-region` descendants. */
		const Stamp = (Root: any) => {
			try {
				if (!Root || Root.nodeType !== 1) return;

				if (Root.matches && Root.matches(Selector)) {
					Root.setAttribute(Attribute, "");
				}

				if (Root.querySelectorAll) {
					const Found = Root.querySelectorAll(Selector);

					for (let Index = 0; Index < Found.length; Index++) {
						Found[Index].setAttribute(Attribute, "");
					}
				}
			} catch {}
		};

		const Observer = new MutationObserver((Records: any[]) => {
			for (const Record of Records) {
				for (const Added of Record.addedNodes) {
					Stamp(Added);
				}
			}
		});

		const Start = () => {
			Stamp(document);

			Observer.observe(document, { childList: true, subtree: true });
		};

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", Start, { once: true });
		} else {
			Start();
		}
	}
}
