//! # Rewrite::Resource::Worker::Workers: collects every `new URL("<worker entry>", import.meta.url)` construction and `FileAccess.asBrowserUri` descriptor call, plus their file-local string constants

/// Collects every `new URL("<worker entry>", import.meta.url)` construction and
/// every `FileAccess.asBrowserUri("<worker entry>")` descriptor call, plus the
/// file-local string constants those calls may name.
pub(crate) struct WorkerWorkers<'a> {
	pub(super) Text: &'a str,

	pub(super) File: &'a str,

	pub(super) Found: Vec<(usize, usize, String)>,

	pub(super) Consts: BBTreeMap<String, String>,
}

pub mod ImplVisit;

pub mod Match;

pub mod Match_Call;

use bbtree::unsync::BBTreeMap;
use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				Argument,
				BindingPattern,
				CallExpression,
				Expression,
				NewExpression,
				VariableDeclarator,
			},
			GetSpan,
		},
		Traverse::{
			Visit,
			walk::{
				walk_call_expression,
				walk_new_expression,
				walk_variable_declarator,
			},
		},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Witness::Fn as Witness,
};
