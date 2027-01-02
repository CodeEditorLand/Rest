//! # Test::Rewrite::Program::Drag::DragPayloadRendersTheExtractedSelectors: the drag set renders the extracted selector lists into the payload

/// The drag set renders the extracted selector lists into the payload.
#[test]
pub fn Fn() {
	match Rewrite::Shapes::Program::Apply::Apply::Fn(
		"vs/workbench/browser/parts/titlebar/titlebarPart.js",

		"export class TitlebarPart {\n}\n",

		Some(&Rewrite::Shapes::Drag::Selectors::DragSelectors {
			Drag:vec![".part.titlebar > .titlebar-drag-region".to_string()],

			NoDrag:vec![".menubar-menu-button".to_string()],
		}),
	)
	.expect("the titlebar part is owned")

	{
		Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(Each) => {
			assert!(Each.contains(".part.titlebar > .titlebar-drag-region"));

			assert!(Each.contains(".menubar-menu-button"));

			assert!(!Each.contains("__LAND_DRAG_SELECTORS__"));

			assert!(!Each.contains("__LAND_NO_DRAG_SELECTORS__"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
