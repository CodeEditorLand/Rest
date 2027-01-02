//! # Rewrite::Shapes::Webview::Tests::Absent_Sandbox_Anchor_Is_Refused: absent sandbox anchor is refused

#[test]
fn Absent_Sandbox_Anchor_Is_Refused() {
	let Broken =
		Pre_Index.replace("newFrame.setAttribute(", "newFrame.setAttributeX(");

	match Apply(Pre_Index_Module, &Broken) {
		Some(Effect::Refused(Reason)) => {
			assert!(Reason.contains("sandbox"));
		},

		Other => panic!("expected refusal, got {:?}", Other),
	}
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::Effect::ContractEffectEnumType as Effect,
	Tests::Support::{
		Pre_Index::Const as Pre_Index,
		Pre_Index_Module::Const as Pre_Index_Module,
	},
};
