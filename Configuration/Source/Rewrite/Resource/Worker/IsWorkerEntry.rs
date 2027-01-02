//! # Rewrite::Resource::Worker::IsWorkerEntry: whether a relative URL names a worker entry

/// Whether a relative URL names a worker entry.
pub(crate) fn Fn(Relative: &str) -> bool {
	let Path = Relative.split('?').next().unwrap_or("");

	let Lower = Path.to_ascii_lowercase();

	Lower.ends_with("workermain.ts")
		|| Lower.ends_with("workermain.tsx")
		|| Lower.ends_with("workermain.js")
		|| Lower.ends_with("iframe.html")
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression, NewExpression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Witness::Fn as Witness,
};
