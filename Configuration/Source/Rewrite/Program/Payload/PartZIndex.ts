// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/PartZIndex.ts: injects the deterministic workbench z-index ladder.
 *
 * @module Payload/PartZIndex
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_PART_ZINDEX__`.
 * - Injects the deterministic workbench z-index ladder (parts, quick-pick, notifications, context-view, hover widgets).
 * - The stylesheet text lives in the sibling `PartZIndex.css` asset. The Rust
 *   entry (`Rewrite::Shapes::Payload::Entry::Part_Z`) embeds it with
 *   `include_str!` and replaces the `__LAND_PART_ZINDEX_CSS__` placeholder in
 *   this program before prepending it.
 * - Idempotent at runtime through its own window flag; the build-time marker
 *   guards a second injection.
 *
 * ## Disabled
 *
 * - Currently disabled by
 *   `Policy::Schema::Rewrite::PayloadDisabled::Kind::Struct` rows, which list
 *   `PartZIndex`. The injected z-index ladder broke workbench layering: HTML
 *   `.monaco-action-bar` menus rendered behind the workbench instead of on
 *   top. Remove the `PartZIndex` row from `Policy::Schema::Rewrite::PayloadDisabled::Containers::Fn()` to re-enable.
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

		const Marker = "__LAND_PART_ZINDEX__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		function InstallStylesheet(): void {
			const Style = document.createElement("style");

			Style.setAttribute("data-land-part-zindex", "1");

			// Replaced with the sibling `PartZIndex.css` text by
			// `Rewrite::Shapes::Payload::Entry::Part_Z` before prepending.
			Style.textContent = "__LAND_PART_ZINDEX_CSS__";

			(document.head ?? document.documentElement).appendChild(Style);
		}

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", InstallStylesheet, {
				once: true,
			});
		} else {
			InstallStylesheet();
		}
	})();
})();
