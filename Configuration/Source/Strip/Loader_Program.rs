//! # Strip::Loader_Program

/// The compiled `Strip/Loader.ts` program: the runtime CSS loader call.
pub(crate) const Const:&str =
	crate::Rewrite::Macro::Script::Script!("Strip/Loader");

use oxc_allocator::Allocator;

use oxc_ast::ast::Statement;

use crate::Patch;
