//! # Rewrite::Shapes::Webview::Tests::Absent_Element_Sandbox_Anchor_Is_Refused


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
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Element_Module::Const as Element_Module;
use crate::Rewrite::Shapes::Webview::Tests::Support::Element::Const as Element;
