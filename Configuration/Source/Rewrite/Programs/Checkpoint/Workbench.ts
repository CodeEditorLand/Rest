// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/Workbench.ts: CP6, the mark before the desktop `Workbench` construction.
 *
 * @module Checkpoint/Workbench
 *
 * ## Contract
 *
 * - Records `performance.mark("land:desktop:CP6:Workbench")` before `const workbench = new Workbench(...)` in `workbench/electron-browser/desktop.main.js` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::Variable_New("workbench", "Workbench")`, `Place::Before`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global and on `// @ts-nocheck`.
 * - Records a mark only; it does not measure the construction's duration.
 */

performance.mark("land:desktop:CP6:Workbench");
