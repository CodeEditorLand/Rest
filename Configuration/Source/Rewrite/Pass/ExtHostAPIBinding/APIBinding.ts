let __landLoadingExtension;
const __landAPIBoundPackages = new Set();
export function setLoadingExtension(extension) {
	__landLoadingExtension = extension;
}
export function takeApiBoundPackages() {
	const roots = [...__landAPIBoundPackages];
	__landAPIBoundPackages.clear();
	return roots;
}
function __landPackageRoot(file) {
	const parts = String(file).split(/[\\/]/);
	let index = -1;
	for (let each = parts.length - 1; each >= 0; each--) {
		if (parts[each] === "node_modules") {
			index = each;
			break;
		}
	}
	if (index === -1 || index + 1 >= parts.length) {
		return undefined;
	}
	let end = index + 2;
	if (parts[index + 1].startsWith("@") && end < parts.length) {
		end++;
	}
	return parts.slice(0, end).join("/").toLowerCase();
}
