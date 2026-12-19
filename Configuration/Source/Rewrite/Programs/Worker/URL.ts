// @ts-nocheck
/**
 * Url - a worker entry resolved against the served origin.
 *
 * Replaces `new URL("<entry>", import.meta.url)` in worker callers.
 * `__LAND_APPLICATION__` is the placement's application path; `__LAND_ENTRY__`
 * is the entry resolved relative to the module that names it.
 */

new URL("__LAND_APPLICATION____LAND_ENTRY__", location.origin)
