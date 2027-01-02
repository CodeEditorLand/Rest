//! # Test::Rewrite::Program::Drag::DragSetOwnsBothTitlebarParts: `Apply` owns both titlebar-part module suffixes and no other module

/// `Apply` owns both titlebar-part module suffixes and no other module.
#[test]
pub fn Fn() {
	let Module = "export class TitlebarPart {\n}\n";

	for Path in [
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",
		"vs/sessions/browser/parts/titlebarPart.js",
	] {
		match Rewrite::Shapes::Program::Apply::Apply::Fn(Path, Module, None)
			.expect("the titlebar part is owned")

		{
			Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(
				Each,
			) => {
				assert!(Each.contains("data-tauri-drag-region"));
			},

			Other => {
				Compositional::Panicked!(
					"expected a rewrite for {Path}, got {:?}",

					Other
				);
			},
		}
	}

	assert_eq!(
		Rewrite::Shapes::Program::Apply::Apply::Fn(
			"vs/workbench/browser/parts/editor/editorPart.js",
			Module,
			None
		),
		None
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
