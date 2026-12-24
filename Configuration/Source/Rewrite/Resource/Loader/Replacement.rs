//! # Rewrite::Resource::Loader::Replacement


/// The base URL the current placement produces.
pub fn Fn() -> String { ReplacementFor(&Witness()) }

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Placement::Struct as Placement;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;
use crate::Rewrite::Resource::Loader::ReplacementFor::Fn as ReplacementFor;
