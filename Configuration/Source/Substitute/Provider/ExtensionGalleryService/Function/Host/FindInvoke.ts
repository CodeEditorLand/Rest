// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Host/FindInvoke.ts: the host invoke function installed by the route's bridge, or `undefined` before install.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Host/FindInvoke
 */

/** The host invoke function installed by the route's bridge, or `undefined` before install. */
export default () => {
	const Land = globalThis;

	const Host = Land.__LAND_HOST__;

	if (Host && typeof Host.Invoke === "function") {
		return Host.Invoke;
	}

	return typeof Land.__LAND_HOST_INVOKE__ === "function"
		? Land.__LAND_HOST_INVOKE__
		: undefined;
};
