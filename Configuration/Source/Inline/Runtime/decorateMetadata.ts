/**
 * # Element/Rest/Configuration/Source/Inline/Runtime/decorateMetadata.ts: the classic TypeScript `__metadata` helper.
 *
 * ## Contract
 *
 * - `_decorateMetadata(<Key>, <Value>) -> <Decorator> | undefined`: returns `Reflect.metadata(<Key>, <Value>)` when `Reflect.metadata` is a function, and `undefined` otherwise.
 *
 * ## Limits
 *
 * - A runtime without the reflect-metadata polyfill gets no metadata and no error.
 */

/** The decorator `Reflect.metadata` produces. */
type MetadataDecorator = (target: unknown, key?: string | symbol) => unknown;

/** The slice of `Reflect` this helper depends on. */
interface MetadataReflect {

	metadata?: (key: unknown, value: unknown) => MetadataDecorator;
}

/** Return `Reflect.metadata(<Key>, <Value>)`, or `undefined` when `Reflect.metadata` is absent. */
export default function _decorateMetadata(
	metadataKey: unknown,

	metadataValue: unknown,
): MetadataDecorator | undefined {

	if (typeof Reflect === "object") {
		const Reflection = Reflect as MetadataReflect;

		if (typeof Reflection.metadata === "function") {
			return Reflection.metadata(metadataKey, metadataValue);
		}
	}

	return undefined;
}
