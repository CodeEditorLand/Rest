//! # Strip::Loader_Program: the compiled `Strip/Loader.ts` program: the runtime CSS loader call

/// The compiled `Strip/Loader.ts` program: the runtime CSS loader call.
pub(crate) const Const: &str =
	crate::Rewrite::Macro::Script::Script!("Strip/Loader");

use Syntactic::{
	Text::Patch,
	TypeScript::Oxc::{Allocator, Ast::ast::Statement},
};
