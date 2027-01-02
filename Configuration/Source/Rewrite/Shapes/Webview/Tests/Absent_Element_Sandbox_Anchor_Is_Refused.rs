//! # Rewrite::Shapes::Webview::Tests::Absent_Element_Sandbox_Anchor_Is_Refused: absent element sandbox anchor is refused

#[test]
fn Absent_Element_Sandbox_Anchor_Is_Refused() {
	let Broken =
		Element.replace("element.sandbox.add(", "element.sandbox.missing(");

	match Apply(Element_Module, &Broken) {
		Some(Effect::Refused(Reason)) => {
			assert!(Reason.contains("sandbox"));

			assert!(Reason.contains("webviewElement.js"));
		},

		Other => panic!("expected refusal, got {:?}", Other),
	}
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::Effect::ContractEffectEnumType as Effect,
	Tests::Support::{
		Element::Const as Element,
		Element_Module::Const as Element_Module,
	},
};
