//! # Rewrite::Shapes::Webview::Tests::Absent_Sandbox_Anchor_Is_Refused

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index_Module::Const as Pre_Index_Module;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index::Const as Pre_Index;


	#[test]
	fn Absent_Sandbox_Anchor_Is_Refused() {
		let Broken = Pre_Index
			.replace("newFrame.setAttribute(", "newFrame.setAttributeX(");

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("sandbox"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}
