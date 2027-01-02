//! # Test::Pipeline::Support::Tree: the fixture tree

/// The fixture tree.
pub fn Fn(Root: &Path) {
	Write(
		Root,
		"vs/workbench/contrib/update/browser/update.contribution.js",
		"export function register() {}\n",
	);

	Write(
		Root,
		"vs/platform/ipc/electron-browser/mainProcessService.js",
		"export class ElectronIPCMainProcessService {}\n",
	);

	Write(Root, "vs/editor/common/theme.js", "import './theme.css';\n");

	Write(
		Root,
		"vs/editor/common/map.js",
		"code();\n//# sourceMappingURL=map.js.map\n",
	);

	Write(
		Root,
		"vs/base/common/network.js",
		"const nodeModulesPath = 'vs/../../node_modules';\n",
	);

	Write(
		Root,
		"vs/editor/common/config/editorOptions.js",
		concat!(
			"register(new EditorBooleanOption(44, 'editContext', true, {}));\n",
		),
	);

	Write(
		Root,
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\nimport './b.js';\n",
	);

	Write(
		Root,
		"vs/platform/theme/browser/iconsStyleSheet.js",
		"function getCSS() {\n    return rules.join(\"\\n\");\n}\n",
	);

	Write(
		Root,
		"vs/workbench/contrib/output/browser/outputServices.js",
		"this.p = this.fileService.createFolder(this.outputLocation).then(() \
		 => undefined);\n",
	);

	Write(
		Root,
		"vs/editor/common/composed.js",
		concat!(
			"import './composed.css';\n",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
			"//# sourceMappingURL=composed.js.map\n",
		),
	);

	Write(Root, "vs/editor/common/model.js", "export const Model = 1;\n");
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Root::Fn as Root,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
