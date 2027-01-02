//! # Test::Pipeline::EveryFamilyIsReachedInOnePass: one pass reaches every family, writes ten modules and leaves each with the bytes its family produces

/// One pass reaches every family, writes ten modules and leaves each with the
/// bytes its family produces.
#[test]
pub fn Fn() {
	let Root = Root("Pass");

	Tree(&Root);

	let Policy = LibraryRest::Apply::Policy::ApplyPolicy {
		Bundled: false,

		Configure: &LibraryRest::Configure::Witness::Fn(),

		Contracts: &Selected(),

		Defines: &[],

		Disable: &LibraryRest::Disable::Witness::Fn(),

		Drag: None,

		Sequential: &LibraryRest::Sequential::Witness::Fn(),

		Services: &[],

		Skip: false,

		SkipUI: false,
	};

	let Report = Apply::Configured::Fn(&Root, &Policy);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert_eq!(Report.Written.len(), 10, "{:?}", Report.Written);

	assert_eq!(Report.Unchanged, 0);

	assert_eq!(
		std::fs::read_to_string(Root.join(
			"vs/workbench/contrib/update/browser/update.contribution.js"
		))
		.expect("the disabled module is readable"),
		LibraryRest::Disable::Body::Const
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/platform/ipc/electron-browser/mainProcessService.js")
		)
		.expect("the substituted module is readable"),
		concat!(
			"export { TauriMainProcessService as \
			 ElectronIPCMainProcessService } ",
			"from \"./TauriMainProcessService.js\";\n",
		)
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/theme.js"))
			.expect("the theme module is readable"),
		"window._LOAD_CSS_WORKER?.(new \
		 URL(\"./theme.css\", import.meta.url).pathname);\n"
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/map.js"))
			.expect("the map module is readable"),
		"code();\n"
	);

	assert!(
		std::fs::read_to_string(Root.join("vs/base/common/network.js"))
			.expect("the network module is readable")
			.contains(LibraryRest::Replace::Package::NodeModulesMarker::Const)
	);

	assert!(
		std::fs::read_to_string(
			Root.join("vs/editor/common/config/editorOptions.js")
		)
		.expect("the options module is readable")
		.contains("'editContext', false")
	);

	assert!(
		std::fs::read_to_string(Root.join("vs/editor/common/composed.js"))
			.expect("the composed module is readable")
			.contains("'vs/../node_modules'")
	);

	assert_eq!(
		std::fs::read_to_string(Root.join("vs/editor/common/model.js"))
			.expect("the unowned module is readable"),
		"export const Model = 1;\n"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Root::Fn as Root,
	Selected::Fn as Selected,
	Tree::Fn as Tree,
	Write::Fn as Write,
};
