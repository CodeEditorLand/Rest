// @ts-nocheck
/**
 * # Rest/Configuration/Source/Strip/Loader.ts: runtime CSS loader call for a rewritten side-effect CSS import.
 *
 * @module Strip/Loader
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into `OUT_DIR/Strip/Loader.js`;
 *   `Strip.rs` includes that output and replaces `__LAND_SOURCE__` with the
 *   JSON-quoted CSS module specifier.
 * - `Strip::CSS` and `Strip::CSSInline` splice the rendered call in place of
 *   the side-effect `.css` import declaration.
 * - Invokes `window._LOAD_CSS_WORKER` with the module-relative URL resolved
 *   against `import.meta.url`.
 *
 * ## Limits
 *
 * - The host page must define `_LOAD_CSS_WORKER`; a missing loader is a no-op
 *   through optional chaining.
 */

window._LOAD_CSS_WORKER?.(new URL(__LAND_SOURCE__, import.meta.url).pathname);
