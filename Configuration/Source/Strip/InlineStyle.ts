// @ts-nocheck
/**
 * # Rest/Configuration/Source/Strip/InlineStyle.ts: inline `<style>` insertion for a found stylesheet.
 *
 * @module Strip/InlineStyle
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into `OUT_DIR/Strip/InlineStyle.js`;
 *   `Strip.rs` includes that output and replaces `__LAND_STYLESHEET__` with
 *   the JSON-escaped stylesheet string.
 * - `Strip::CSSInline` splices the rendered IIFE in place of a side-effect
 *   `.css` import when the stylesheet text is available.
 *
 * ## Limits
 *
 * - Appends the `<style>` element to `document.head`; the host document must
 *   be available when the module runs.
 */

(function () {
	const s = document.createElement("style");

	s.textContent = __LAND_STYLESHEET__;

	document.head.appendChild(s);
})();
