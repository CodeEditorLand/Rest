// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/ModuleImport.ts: one module-worker script line.
 *
 * @module Worker/ModuleImport
 *
 * ## Contract
 *
 * - Produces `import '__LAND_ENTRY__';` with `__LAND_ENTRY__` replaced by the script or entry specifier (mechanism: `Programs.rs` `Script_Lines`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `__LAND_ENTRY__` placeholder and on `// @ts-nocheck`.
 * - Loads one specifier per rendered line and performs no resolution or error handling.
 */

import '__LAND_ENTRY__';
