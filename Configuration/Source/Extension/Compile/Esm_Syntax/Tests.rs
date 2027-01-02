//! # Extension::Compile::Esm_Syntax::Tests: ESM syntax detection tests: static imports/exports, `import.meta` and non-ESM fallbacks

use super::Fn;

#[test]
fn static_imports_and_exports_are_detected() {
	for Source in [
		"import { A } from \"./a.js\";\n",
		"import {\n\tA,\n\tB,\n} from \"./a.js\";\n",
		"import './side-effect.js';\n",
		"export const A = 1;\n",
		"export function F() {}\n",
		"export default 1;\n",
		"export { A } from \"./a.js\";\n",
		"export { A };\n",
		"export * from \"./a.js\";\n",
		"export * as NS from \"./a.js\";\n",
	] {
		assert!(Fn(Source), "ESM syntax not detected in: {Source}");
	}
}

#[test]
fn comments_strings_and_identifiers_are_not_esm() {
	for Source in [
		"// import { A } from \"./a.js\";\nmodule.exports = {};\n",
		"/* export const A = 1; */\nmodule.exports = {};\n",
		"const S = \"import { A } from './a.js';\";\n",
		"const T = `export default 1`;\n",
		"const importData = 1;\n",
		"const exportCount = 2;\n",
		"module.exports = { importData, exportCount };\n",
	] {
		assert!(!Fn(Source), "false positive in: {Source}");
	}
}

#[test]
fn dynamic_import_is_not_stale_esm() {
	assert!(!Fn("async function F() { return import('./lazy.js'); }\n"));
}

#[test]
fn import_meta_is_detected_anywhere() {
	assert!(Fn("const U = import.meta.url;\n"));

	assert!(Fn("function F() {\n\treturn import.meta;\n}\n"));
}

#[test]
fn malformed_input_falls_back_to_the_line_scan() {
	assert!(Fn("import { A } from\n"));

	assert!(!Fn("const = ;\n"));
}
