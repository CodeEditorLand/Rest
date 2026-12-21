// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Drag/Titlebar.ts: stamps the Tauri drag region on the workbench titlebar.
 *
 * @module Drag/Titlebar
 *
 * ## Contract
 *
 * - Prepended to `vs/workbench/browser/parts/titlebar/titlebarPart.js` and
 *   `vs/sessions/browser/parts/titlebarPart.js` (mechanism: `Program.rs`
 *   `Drag_Steps` `Find::Module`, `Place::Prepend`).
 * - `__LAND_DRAG_SELECTORS__` and `__LAND_NO_DRAG_SELECTORS__` are rendered by
 *   `Rewrite::Program::Apply` from `Rewrite::Drag::Extract`: the selectors of
 *   the tree's `-webkit-app-region: drag` and `no-drag` rules.
 * - Marks `performance.mark("land:titlebar:drag")` once per document and
 *   stamps `data-tauri-drag-region` on every `.titlebar-drag-region` element
 *   and every drag selector match, and `data-tauri-drag-region="false"` on
 *   every no-drag selector match, at start and as nodes are added (mechanism:
 *   `MutationObserver` on `document`).
 * - Stamps only in a DOM document with `MutationObserver`; the program is a
 *   no-op elsewhere.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `document`, `performance`,
 *   `MutationObserver` and `globalThis` globals and on `// @ts-nocheck`.
 * - A selector the engine rejects is skipped, not fatal; the remaining
 *   selectors still stamp.
 * - Tauri's window plugin owns the drag itself (`plugin:window|start_dragging`
 *   and macOS double-click maximize) and the capability must allow
 *   `core:window:allow-start-dragging`; this program only marks the regions.
 *
 * Because: WKWebView ignores Electron's `-webkit-app-region: drag` CSS the
 * workbench titlebar relies on, and Tauri drags from
 * `data-tauri-drag-region` instead; the classification is captured at build
 * time because WKWebView drops the declaration at parse time.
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

		const DragSelectors: string[] = __LAND_DRAG_SELECTORS__;

		const NoDragSelectors: string[] = __LAND_NO_DRAG_SELECTORS__;

		/** Sets the attribute when the element does not carry the value yet. */
		const Stamp_One = (Element: any, Value: string) => {
			try {
				if (
					Element.getAttribute &&
					Element.getAttribute(Attribute) !== Value
				) {
					Element.setAttribute(Attribute, Value);
				}
			} catch {}
		};

		/** Stamps every match of one selector list under `Root`. */
		const Stamp_Selectors = (
			Root: any,

			Selectors: string[],

			Value: string,
		) => {
			for (const Each of Selectors) {
				try {
					if (!Root.querySelectorAll) return;

					const Found = Root.querySelectorAll(Each);

					for (let Index = 0; Index < Found.length; Index++) {
						Stamp_One(Found[Index], Value);
					}
				} catch {}
			}
		};

		/** Stamps one element and its descendants. */
		const Stamp = (Root: any) => {
			try {
				if (!Root || Root.nodeType !== 1) return;

				if (Root.matches && Root.matches(Selector)) {
					Stamp_One(Root, "");
				}

				Stamp_Selectors(Root, DragSelectors, "");

				Stamp_Selectors(Root, NoDragSelectors, "false");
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
