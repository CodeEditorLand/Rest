//! # Rewrite::Shapes::Webview::Apply::Apply


/// Apply every webview transform owned by `Module`, or `None` when unowned.
pub fn Fn(Module:&str, Text:&str) -> Option<Effect> {
	let Normal = Module.replace('\\', "/");

	match Normal.ends_with(Pre_Index_Suffix) {
		true => Some(Apply_Pre_Index(Text)),

		false => {
			match Normal.ends_with(Element_Suffix) {
				true => Some(Apply_Element(Text)),

				false => None,
			}
		},
	}
}

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Contract::Pre_Index_Suffix::Const as Pre_Index_Suffix;
use crate::Rewrite::Shapes::Webview::Contract::Element_Suffix::Const as Element_Suffix;
use crate::Rewrite::Shapes::Webview::Apply::Apply_Pre_Index::Fn as Apply_Pre_Index;
use crate::Rewrite::Shapes::Webview::Apply::Apply_Element::Fn as Apply_Element;
