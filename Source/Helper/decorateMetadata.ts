/**
 * decorateMetadata - the classic TypeScript `__metadata`.
 *
 * A no-op where `Reflect.metadata` is absent, which is what TypeScript emits.
 */
export default function _decorateMetadata(metadataKey, metadataValue) {
	if (typeof Reflect === "object" && typeof Reflect.metadata === "function") {
		return Reflect.metadata(metadataKey, metadataValue);
	}
}
