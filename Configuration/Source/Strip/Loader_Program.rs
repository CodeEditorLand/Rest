//! # Strip::Loader_Program

/// The compiled `Strip/Loader.ts` program: the runtime CSS loader call.
pub(crate) const Const:&str =
	crate::Rewrite::Macro::Script::Script!("Strip/Loader");

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;

use crate::Patch;
