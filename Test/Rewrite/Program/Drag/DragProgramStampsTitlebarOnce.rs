//! # Test::Rewrite::Program::Drag::DragProgramStampsTitlebarOnce: the drag-region program is prepended to a titlebar module once, stamps the Tauri attribute and marks the module with its marker

/// The drag-region program is prepended to a titlebar module once, stamps the
/// Tauri attribute and marks the module with its marker.
#[test]
pub fn Fn() {
	let Out = match Rewrite::Shapes::Program::Fn(
		concat!(
			"export class TitlebarPart {\n",

			"	createContentArea(parent) {\n",

			"		this.dragRegion = prepend(this.rootContainer, 	$(\"div.titlebar-drag-region\"));\n",

			"	}\n",

			"}\n",
		),

		Rewrite::Shapes::Program::Marker::Drag_Marker::Const,

		Rewrite::Shapes::Program::Configure::Drag::Fn(),
	) {
		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => {
			Each
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.starts_with("if (!globalThis"));

	assert!(Out.contains("data-tauri-drag-region"));

	assert!(Out.contains("land:titlebar:drag"));

	assert!(Out.contains("MutationObserver"));

	assert!(Out.contains("export class TitlebarPart"));

	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			&Out,

			Rewrite::Shapes::Program::Marker::Drag_Marker::Const,

			Rewrite::Shapes::Program::Configure::Drag::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
