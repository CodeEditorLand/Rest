// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Worker/URL.ts: a worker entry resolved against the served origin.
 *
 * @module Worker/URL
 *
 * ## Contract
 *
 * - Produces `new URL("__LAND_APPLICATION____LAND_ENTRY__", location.origin)`, replacing `__LAND_APPLICATION__` with the placement's application path and `__LAND_ENTRY__` with the entry resolved relative to the naming module (mechanism: `Programs.rs` `Worker_Url_For`).
 * - Replaces a `new URL("<entry>", import.meta.url)` construction in a worker caller (mechanism: `Rewrite::Worker::Fn`, matches only `WorkerMain.{ts,tsx,js}` and `Iframe.html` targets).
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the `location` global and on `// @ts-nocheck`.
 * - Does not resolve the entry itself; the caller passes the already resolved path.
 */

new URL("__LAND_APPLICATION____LAND_ENTRY__", location.origin)
