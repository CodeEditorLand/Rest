//! # Rewrite::Shapes::Webview::Tests::Element_Strips_Sandbox_And_Second_Run_Is_Satisfied

#[test]
fn Element_Strips_Sandbox_And_Second_Run_Is_Satisfied() {

	let First = match Apply(Element_Module, Element) {
		Some(Effect::Rewritten(Text)) => Text,

		Other => panic!("expected rewrite, got {:?}", Other),
	};

	assert!(First.contains(Marker_Sandbox));

	assert!(!First.contains("element.sandbox.add"));

	assert_eq!(Apply(Element_Module, &First), Some(Effect::Satisfied));
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::{
		Effect::Enum as Effect,
		Marker_Sandbox::Const as Marker_Sandbox,
	},
	Tests::Support::{
		Element::Const as Element,
		Element_Module::Const as Element_Module,
	},
};
