/**
 * decorateMetadata - the classic TypeScript `__metadata`.
 *
 * A no-op where `Reflect.metadata` is absent, which is what TypeScript emits: a
 * runtime without the reflect-metadata polyfill gets no metadata and no error.
 */

/** The decorator `Reflect.metadata` produces. */
type MetadataDecorator = (target: unknown, key?: string | symbol) => unknown;

/** The slice of `Reflect` this helper depends on. */
interface MetadataReflect {

	metadata?: (key: unknown, value: unknown) => MetadataDecorator;
}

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
