//! # Strip::Inline_Style_Program: the compiled `Strip/InlineStyle.ts` program: the inline `<style>` insertion

/// The compiled `Strip/InlineStyle.ts` program: the inline `<style>`
/// insertion.
pub(crate) const Const: &str =
	crate::Rewrite::Macro::Script::Script!("Strip/InlineStyle");

use Syntactic::{
	Text::Patch,
	TypeScript::Oxc::{Allocator, Ast::ast::Statement},
};
