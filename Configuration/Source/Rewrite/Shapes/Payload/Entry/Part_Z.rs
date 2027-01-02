//! # Rewrite::Shapes::Payload::Entry::Part_Z: the `PartZIndex` payload program: the compiled `Payload/PartZIndex.ts` injector with the sibling `Payload/PartZIndex.css` stylesheet
//!
//! The `PartZIndex` payload program: the compiled `Payload/PartZIndex.ts`
//! injector with the sibling `Payload/PartZIndex.css` stylesheet inlined at
//! the `__LAND_PART_ZINDEX_CSS__` placeholder.
//!
//! The payload is currently disabled in
//! `Policy::Schema::Rewrite::PayloadDisabled::Kind::Struct` rows; removing
//! `"PartZIndex"` from that list re-enables it. The definition, program and
//! stylesheet asset stay in place meanwhile.

/// The placeholder token in `PartZIndex.ts` replaced with the stylesheet text.
pub(crate) const Placeholder: &str = "__LAND_PART_ZINDEX_CSS__";

/// The compiled injector program, before the stylesheet is inlined.
pub(crate) const Template: &str = Payload!("PartZIndex");

/// The extracted stylesheet asset, embedded with `include_str!` like the
/// GPU-layer sheets.
pub(crate) const Stylesheet: &str =
	include_str!("../../../Program/Payload/PartZIndex.css");

/// Inline the stylesheet into an injector program template.
///
/// The placeholder is a JavaScript string literal in the compiled injector;
/// `Rewrite::Ast::Placeholder` finds that literal through OXC and escapes the
/// stylesheet for a string literal (quotes, backslashes, newlines, tabs), so
/// no hand-written escape loop or raw `str::replace` is needed.
pub(crate) fn Inline(Source: &str) -> String {
	crate::Rewrite::Ast::Placeholder::Fn(Source, &[(Placeholder, Stylesheet)])
}

/// The assembled payload program, built once on first use.
static Program: std::sync::LazyLock<String> =
	std::sync::LazyLock::new(|| Inline(Template));

/// Return the assembled payload program.
pub(crate) fn Fn() -> &'static str { Program.as_str() }

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
