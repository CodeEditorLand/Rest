// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Gallery/IdentifierOf.ts: the extension's `publisher.name` identifier, from either shape.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Gallery/IdentifierOf
 */

/** The extension's `publisher.name` identifier, from either shape. */
export default (Value) => {
	if (!Value) return undefined;

	if (typeof Value === "string") return Value;

	if (typeof Value.id === "string") return Value.id;

	if (typeof Value.identifier?.id === "string") return Value.identifier.id;

	return undefined;
};
