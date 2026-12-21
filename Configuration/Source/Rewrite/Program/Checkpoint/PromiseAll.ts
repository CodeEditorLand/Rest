// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Checkpoint/PromiseAll.ts: CP5, the mark before the desktop `agentsModeService` promise.
 *
 * @module Checkpoint/PromiseAll
 *
 * ## Contract
 *
 * - Records `performance.mark("land:desktop:CP5:PromiseAll")` before the `const agentsModeService = await Promise.all(...)` destructuring in `workbench/electron-browser/desktop.main.js` (mechanism: `Programs.rs` `Checkpoint_Steps` `Find::Variable_Promise("agentsModeService")`, `Place::Before`).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `performance` global and on `// @ts-nocheck`.
 * - Records a mark only; it does not measure the promise's duration or handle its rejection.
 */

performance.mark("land:desktop:CP5:PromiseAll");
