// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Loader/BaseURL.ts: the workbench's base URL, rebased on the served application path.
 *
 * @module Loader/BaseURL
 *
 * ## Contract
 *
 * - Replaces the loader's `new URL` construction whose first argument is a template literal whose last quasi contains `/out/` in `vs/code/electron-browser/workbench/workbench.js` with `new URL(location.origin + "<Application>")` (mechanism: `Rewrite::Loader::Fn`).
 * - `__LAND_APPLICATION__` is replaced with the placement's application path (mechanism: `Programs.rs` `Loader_Base_Url_For`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `location` global and on `// @ts-nocheck`.
 * - Does not inspect the second `new URL` argument and replaces only the first matching construction.
 */

new URL(location.origin + "__LAND_APPLICATION__")
