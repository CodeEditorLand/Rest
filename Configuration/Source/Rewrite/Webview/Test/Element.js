function _createElement(element) {

	element.sandbox.add(
		"allow-scripts",

		"allow-same-origin",

		"allow-forms",

		"allow-pointer-lock",

		"allow-downloads",
	);

	return element;
}
