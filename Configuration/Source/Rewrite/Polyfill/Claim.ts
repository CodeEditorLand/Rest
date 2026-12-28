/**
 * # Rest/Configuration/Source/Rewrite/Polyfill/Claim.ts: one-shot install guard shared by the shell polyfills.
 *
 * @module Rewrite/Polyfill/Claim
 *
 * ## Contract
 *
 * - `Claim(<Key>) -> boolean`: marks `<Key>` on `window` as claimed and returns `true`; a second call for the same `<Key>` returns `false`.
 * - Refuses to claim when there is no `window` (SSR) or `<Key>` is already `true`: returns `false` (mechanism: the `typeof window` check and the `Registry[Key] === true` test).
 *
 * ## Limits
 *
 * - The guard is a plain `true` property on `window`; any code that sets `<Key>` to `true` claims it.
 */

/** Claim `Key` on `window` for one install. */
export function Claim(Key: string): boolean {

	if (typeof window === "undefined") return false;

	const Registry = window as unknown as Record<string, unknown>;

	if (Registry[Key] === true) return false;

	Registry[Key] = true;

	return true;
}
