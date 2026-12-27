// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/WorkbenchInteractivity.ts: injects a stylesheet forcing `pointer-events: auto` on the workbench part shells, input/action surfaces and Monaco's input textarea, hiding `.hidden` parts and zeroing shell transition durations.
 *
 * @module Payload/WorkbenchInteractivity
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__`.
 * - Injects a stylesheet forcing `pointer-events: auto` on the workbench part shells, input/action surfaces and Monaco's input textarea, hiding `.hidden` parts and zeroing shell transition durations.
 * - Never forces `visibility` or `opacity` on workbench internals: VS Code owns
 *   those states (for example the menu check column is hidden until an item is
 *   checked), and overriding them here leaks a codicon tick onto every menu row.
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
	// workbench.js doesn't trip `InjectWorkbenchInteractivityCSS`'s
	// idempotency check and skip re-applying the new (less-aggressive)
	// rules. Older `__LAND_WORKBENCH_INTERACTIVITY_CSS__` strings still
	// exist as dead comments in patched bundles - harmless.
	function WorkbenchInteractivityCSS(): void {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		function InstallStylesheet(): void {
			const Style = document.createElement("style");

			Style.setAttribute("data-land-workbench-interactivity", "1");

			Style.textContent = [
				// CRITICAL: do NOT blanket-force `visibility: visible` or
				// `opacity: 1` on workbench parts. Suggest widgets, hover
				// popups, the inactive editor groups, and a dozen other
				// `.monaco-list` / `.editor-instance` overlays are
				// intentionally `visibility: hidden` until the user
				// triggers them. Forcing them visible AND `pointer-events:
				// auto` plants invisible event-capturing rectangles over
				// the editor that absorb clicks before Monaco's
				// `mousedown` handler fires - which presents to the user
				// as "I clicked the editor, the cursor blinks, but typing
				// doesn't work" because the click never reached the
				// editor in the first place.
				//
				// The minimum-viable rule is `pointer-events: auto` on the
				// SHELLS the workbench draws inside (parts + their content
				// containers + the visible-by-default activity / status
				// bars). That alone defends against an inherited
				// `pointer-events: none` cascade without poisoning the
				// pop-over event chain. Visibility / opacity are left
				// alone - the workbench manages those itself.
				".monaco-workbench .part,",

				".monaco-workbench .part > .content,",

				".monaco-workbench .part > .title,",

				".monaco-workbench .activitybar,",

				".monaco-workbench .statusbar,",

				".monaco-workbench .titlebar {",

				"  pointer-events: auto !important;",

				"}",

				// `display: none` for `.hidden` parts: stock VS Code uses
				// CSS class toggles to hide parts; if a different polyfill
				// or the bundled-electron entry leaks `display: flex` onto
				// a `.hidden` part, this rule re-asserts the intent.
				".monaco-workbench .part.hidden,",

				".monaco-workbench .part.empty,",

				".monaco-workbench .composite.hidden,",

				".monaco-workbench .panel.hidden,",

				".monaco-workbench .pane.hidden,",

				".monaco-workbench .viewlet.hidden {",

				"  display: none !important;",

				"}",

				// Zero-duration transitions on the visible part shells so
				// panel resize / sidebar toggle finishes in one frame
				// rather than animating through a half-painted state. We
				// scope this to the SHELLS (`.part`, `.activitybar`,
				// `.statusbar`, `.titlebar`); leaving inner widgets
				// (suggest, hover) free to animate with their own timing
				// avoids a perceived "snap" mid-popup.
				".monaco-workbench .part,",

				".monaco-workbench .activitybar,",

				".monaco-workbench .statusbar,",

				".monaco-workbench .titlebar {",

				"  transition-duration: 0s !important;",

				"  animation-duration: 0s !important;",

				"}",

				// Interactivity only: `pointer-events: auto` keeps the input and
				// action surfaces clickable. Do NOT force `visibility: visible`
				// or `opacity: 1` here: VS Code deliberately hides many of
				// these nodes until a state change, including
				// `.menu-item-check` (visibility: hidden until the menu item is
				// `.checked`). An `!important` visibility override on `.codicon`
				// leaks the check-column tick onto EVERY menu item, so unchecked
				// checkbox items render a tick beside their label and every row
				// shows the check-column codicon. Visibility and opacity belong
				// to the workbench.
				".monaco-workbench .monaco-inputbox,",

				".monaco-workbench .monaco-inputbox > .ibwrapper,",

				".monaco-workbench .monaco-inputbox input,",

				".monaco-workbench .monaco-inputbox textarea,",

				".monaco-workbench .monaco-findInput,",

				".monaco-workbench .monaco-action-bar,",

				".monaco-workbench .action-item,",

				".monaco-workbench .action-label,",

				".monaco-workbench .codicon {",

				"  pointer-events: auto !important;",

				"}",

				// Monaco's keyboard input target. The hidden `<textarea
				// class="inputarea">` lives inside `.monaco-editor >
				// .overflow-guard > .inputarea` and receives every
				// keystroke once the editor is focused. WKWebView under
				// Tauri sometimes inherits a `pointer-events:none` from
				// an ancestor stacking-context container (the now-disabled
				// PartZIndex payload used to put `isolation:isolate` on
				// `.editor`, and the chain of nested overflow guards each
				// have `position:absolute; pointer-events: auto/none`
				// toggles). Pin the textarea + the immediate
				// containers so the chain stays interactive regardless of
				// what stacking context lives above. Use the *most*
				// specific selectors so we don't blanket-fix unrelated
				// `<textarea>` elements outside Monaco.
				".monaco-workbench .monaco-editor,",

				".monaco-workbench .monaco-editor .overflow-guard,",

				".monaco-workbench .monaco-editor .monaco-scrollable-element,",

				".monaco-workbench .monaco-editor .lines-content,",

				".monaco-workbench .monaco-editor .view-lines,",

				".monaco-workbench .monaco-editor .inputarea {",

				"  pointer-events: auto !important;",

				"}",

				// The textarea itself is intentionally semi-transparent
				// (Monaco paints the cursor + selection on a separate
				// layer) so we can NOT force `opacity:1` here - that
				// would paint the textarea ON TOP of the rendered text.
				// We DO need `position` to stay sane and `disabled` /
				// `readonly` to NOT be set: Monaco controls those at
				// runtime; resetting them via CSS would lock the
				// textarea out of input. Limit ourselves to
				// `pointer-events`.
				".monaco-workbench .monaco-editor textarea.inputarea {",

				"  pointer-events: auto !important;",

				"}",
			].join("\n");

			(document.head ?? document.documentElement).appendChild(Style);
		}

		if (document.readyState === "loading") {
			document.addEventListener("DOMContentLoaded", InstallStylesheet, {
				once: true,
			});
		} else {
			InstallStylesheet();
		}
	}

	WorkbenchInteractivityCSS();
})();
