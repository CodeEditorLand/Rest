//! # Rewrite::Shapes::Webview::Tests::Absent_Service_Worker_Anchor_Is_Refused: absent service worker anchor is refused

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

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::Effect::ContractEffectEnumType as Effect,
	Tests::Support::{
		Pre_Index::Const as Pre_Index,
		Pre_Index_Module::Const as Pre_Index_Module,
	},
};
