//! # Strip::Inline_Style_Program

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;

use crate::Patch;


/// The compiled `Strip/InlineStyle.ts` program: the inline `<style>`
/// insertion.
pub(crate) const Const:&str = crate::Rewrite::Macro::Script::Script!("Strip/InlineStyle");
