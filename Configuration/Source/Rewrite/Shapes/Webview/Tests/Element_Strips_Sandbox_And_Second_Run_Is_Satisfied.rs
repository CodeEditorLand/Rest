//! # Rewrite::Shapes::Webview::Tests::Element_Strips_Sandbox_And_Second_Run_Is_Satisfied

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Sandbox::Const as Marker_Sandbox;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Element_Module::Const as Element_Module;
use crate::Rewrite::Shapes::Webview::Tests::Support::Element::Const as Element;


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
