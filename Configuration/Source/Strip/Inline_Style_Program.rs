//! # Strip::Inline_Style_Program

/// The compiled `Strip/InlineStyle.ts` program: the inline `<style>`
/// insertion.
pub(crate) const Const:&str =
	crate::Rewrite::Macro::Script::Script!("Strip/InlineStyle");

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;

use crate::Patch;
