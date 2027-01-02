// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Function/Decorator/Decorate.ts: legacy TypeScript `_decorate` helper for class and member decorators.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Function/Decorator/Decorate
 */

export default function (decorators, target, key, desc) {
	const Count = arguments.length;

	let Result =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(target, key))
				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(decorators, target, key, desc);
	} else {
		let Applied;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? Each(Result)
						: Count > 3
							? Each(target, key, Result)
							: Each(target, key)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(target, key, Result);
	}

	return Result;
}
