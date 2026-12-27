//! # Rewrite::Shapes::Payload::Entry::Part_Z
//!
//! The `PartZIndex` payload program: the compiled `Payload/PartZIndex.ts`
//! injector with the sibling `Payload/PartZIndex.css` stylesheet inlined at
//! the `__LAND_PART_ZINDEX_CSS__` placeholder.
//!
//! The payload is currently disabled in
//! `Rewrite::Shapes::Payload::Table::Payload_Table::Disabled`; removing
//! `"PartZIndex"` from that list re-enables it. The definition, program and
//! stylesheet asset stay in place meanwhile.

/// The placeholder token in `PartZIndex.ts` replaced with the stylesheet text.
pub(crate) const Placeholder:&str = "__LAND_PART_ZINDEX_CSS__";

/// The compiled injector program, before the stylesheet is inlined.
pub(crate) const Template:&str = Payload!("PartZIndex");

/// The extracted stylesheet asset, embedded with `include_str!` like the
/// GPU-layer sheets.
pub(crate) const Stylesheet:&str =
	include_str!("../../../Program/Payload/PartZIndex.css");

/// Escape `Text` as the body of a JavaScript string literal.
fn Escape(Text:&str) -> String {
	let mut Escaped = String::with_capacity(Text.len());

	for Character in Text.chars() {
		match Character {
			'\\' => Escaped.push_str("\\\\"),

			'"' => Escaped.push_str("\\\""),

			'\'' => Escaped.push_str("\\'"),

			'\n' => Escaped.push_str("\\n"),

			'\r' => Escaped.push_str("\\r"),

			'\t' => Escaped.push_str("\\t"),

			'\u{2028}' => Escaped.push_str("\\u2028"),

			'\u{2029}' => Escaped.push_str("\\u2029"),

			Each => Escaped.push(Each),
		}
	}

	Escaped
}

/// Inline the stylesheet into an injector program template.
pub(crate) fn Inline(Source:&str) -> String {
	Source.replace(Placeholder, &Escape(Stylesheet))
}

/// The assembled payload program, built once on first use.
static Program:std::sync::LazyLock<String> =
	std::sync::LazyLock::new(|| Inline(Template));

/// Return the assembled payload program.
pub(crate) fn Fn() -> &'static str { Program.as_str() }

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::Enum as Effect,
};
