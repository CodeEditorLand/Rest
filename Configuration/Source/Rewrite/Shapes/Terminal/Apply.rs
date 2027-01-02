//! # Rewrite::Shapes::Terminal::Apply: replace `_connectToDirectProxy` with the `_localPtyService` body

/// Replace `_connectToDirectProxy` with the `_localPtyService` body.
///
/// Both the target method and the replacement method are located in the OXC
/// AST; the target method's full `MethodDefinition` span is replaced with the
/// compiled method text through `Patch`. This handles braces, strings and
/// comments inside the method body without a manual brace scan.
pub fn Fn(Module: &str, Text: &str) -> Option<Effect> {
	if !Spatial::Path::Slash::Fn(Module).ends_with(Module_Suffix) {
		return None;
	}

	if Text.contains(Marker) {
		return Some(Effect::Satisfied);
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::mjs(),
	);

	if Parsed.diagnostics.has_errors() {
		return Some(Effect::Refused(
			"the terminal backend module does not parse".to_string(),
		));
	}

	let Some((Start, End)) = crate::Rewrite::Ast::Method_Span::Fn(
		&Parsed.program,
		"_connectToDirectProxy",
	) else {
		return Some(Effect::Refused(format!(
			"the `{Signature}` method was not found"
		)));
	};

	let Some(Body) = Land_Body() else {
		return Some(Effect::Refused(format!(
			"the Terminal/Body program does not carry `{Signature}`"
		)));
	};

	let Some(Expected) = Text.get(Start..End) else {
		return Some(Effect::Refused(
			"the `_connectToDirectProxy` method span is outside the module"
				.to_string(),
		));
	};

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::PatchEdit {
			End,

			Expected: Expected.to_string(),

			Replacement: Body.trim_end().to_string(),

			Start,
		}],
	) {
		Ok(Each) => Some(Effect::Rewritten(Each)),

		Err(Cause) => {
			Some(Effect::Refused(format!(
				"the terminal method patch was refused: {Cause:?}"
			)))
		},
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::Oxc::{Allocator, SourceType},
};

use crate::Rewrite::Shapes::Terminal::{
	Effect::TerminalEffectEnum as Effect,
	Land_Body::Fn as Land_Body,
	Marker::Const as Marker,
	Module_Suffix::Const as Module_Suffix,
	Signature::Const as Signature,
};
