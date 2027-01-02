//! # Rewrite::Shapes::Payload::Tests::PartZIndex_Disabled_And_Stylesheet_Is_External: `PartZIndex` is disabled centrally, so its marker and z-index ladder never reach workbench output while its injector and stylesheet asset stay intact

/// `PartZIndex` is disabled centrally, so its marker and z-index ladder never
/// reach generated workbench output, while its injector and external stylesheet
/// asset stay intact for a later re-enable.
#[test]
fn PartZIndex_Disabled_And_Stylesheet_Is_External() {
	let First = match Apply(
		"vs/code/browser/workbench/workbench.js",
		"export const workbench = 1;\n",
		false,
		false,
	) {
		Some(Effect::Rewritten(Each)) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(
		!First.contains(
			Store::Foundation::Vocabulary::Marker::Payload_Part_Z::Const
		),
		"the disabled PartZIndex payload marker must not reach workbench output"
	);

	assert!(
		!First.contains("data-land-part-zindex"),
		"the disabled PartZIndex injector must not reach workbench output"
	);

	assert!(
		!First.contains("z-index: 2600"),
		"the disabled PartZIndex z-index ladder must not reach workbench output"
	);

	let Template = crate::Rewrite::Shapes::Payload::Entry::Part_Z::Template;

	let Stylesheet = crate::Rewrite::Shapes::Payload::Entry::Part_Z::Stylesheet;

	assert!(
		Template.contains("__LAND_PART_ZINDEX_CSS__"),
		"the compiled injector must keep the stylesheet placeholder"
	);

	assert!(
		!Template.contains("z-index: 2550")
			&& !Template.contains(".monaco-workbench .context-view"),
		"the injector must not embed the z-index ladder stylesheet inline"
	);

	assert!(
		Stylesheet.contains(".monaco-workbench .context-view")
			&& Stylesheet.contains("z-index: 2600 !important;")
			&& Stylesheet.contains("isolation: isolate;"),
		"the sibling PartZIndex.css asset must keep the extracted z-index ladder"
	);

	let Program = crate::Rewrite::Shapes::Payload::Entry::Part_Z::Fn();

	assert!(
		Program
			.contains(".monaco-workbench .part {\\n\\tisolation: isolate;\\n}")
			&& Program.contains("z-index: 2600 !important;"),
		"the preserved PartZIndex program must still inline the JS-escaped stylesheet asset when re-enabled"
	);

	assert!(
		!Program.contains("\"__LAND_PART_ZINDEX_CSS__\""),
		"the preserved PartZIndex program must not keep the unresolved stylesheet placeholder"
	);
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Apply::Apply::Fn as Apply,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
