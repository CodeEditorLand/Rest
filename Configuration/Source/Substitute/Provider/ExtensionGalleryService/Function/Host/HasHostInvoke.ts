// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Host/HasHostInvoke.ts: whether the Mountain host invoke is installed.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Host/HasHostInvoke
 */

import FindInvoke from "./FindInvoke.js";

/**
 * Whether the Mountain host invoke is installed. Land's runtime installs it
 * and the gallery is served by Mountain; browser unit tests and the Node CLI
 * have no host, so the upstream network implementation must run unchanged.
 */
export default () => typeof FindInvoke() === "function";
