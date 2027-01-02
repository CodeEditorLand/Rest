// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Decorator/DecorateParameter.ts: legacy TypeScript `_decorateParam` helper for parameter decorators.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Decorator/DecorateParameter
 */

export default (paramIndex, decorator) => {
	return function (target, key) {
		decorator(target, key, paramIndex);
	};
};
