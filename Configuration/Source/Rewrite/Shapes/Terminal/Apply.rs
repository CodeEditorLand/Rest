//! # Rewrite::Shapes::Terminal::Apply


/// Replace `_connectToDirectProxy` with the `_localPtyService` body.
pub fn Fn(Module:&str, Text:&str) -> Option<Effect> {
	if !Module.replace('\\', "/").ends_with(Module_Suffix) {
		return None;
	}

	if Text.contains(Marker) {
		return Some(Effect::Satisfied);
	}

	let Some(Start) = Text.find(Signature) else {
		return Some(Effect::Refused(format!(
			"the `{Signature}` method was not found"
		)));
	};

	let Some(End) = Block_End(Text, Start) else {
		return Some(Effect::Refused(
			"the `_connectToDirectProxy` body closing brace was not found"
				.to_string(),
		));
	};

	Some(Effect::Rewritten(format!(
		"{}{}{}",
		&Text[..Start],
		(match Land_Body() {
			Some(Each) => Each,

			None => {
				return Some(Effect::Refused(format!(
					"the Terminal/Body program does not carry `{Signature}`"
				)));
			},
		})
		.trim_end(),
		&Text[End..]
	)))
}

use crate::Rewrite::Shapes::Terminal::Marker::Const as Marker;
use crate::Rewrite::Shapes::Terminal::Signature::Const as Signature;
use crate::Rewrite::Shapes::Terminal::Module_Suffix::Const as Module_Suffix;
use crate::Rewrite::Shapes::Terminal::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Terminal::Land_Body::Fn as Land_Body;
use crate::Rewrite::Shapes::Terminal::Block_End::Fn as Block_End;
