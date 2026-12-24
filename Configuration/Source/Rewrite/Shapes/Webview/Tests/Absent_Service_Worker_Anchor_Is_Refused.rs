//! # Rewrite::Shapes::Webview::Tests::Absent_Service_Worker_Anchor_Is_Refused

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index_Module::Const as Pre_Index_Module;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index::Const as Pre_Index;


	#[test]
	fn Absent_Service_Worker_Anchor_Is_Refused() {
		let Broken =
			Pre_Index.replace("searchParams.has(", "searchParams.missing(");

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("service-worker"));

				assert!(Reason.contains("disableServiceWorker"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}
