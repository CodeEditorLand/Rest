//! # Rewrite::Resource::Worker::Workers::Match_Call: record one `FileAccess.asBrowserUri` descriptor call when it names a worker entry or the extension-host iframe

impl<'a> WorkerWorkers<'a> {
	/// Record one `FileAccess.asBrowserUri("<worker entry>")` descriptor call
	/// when it names a worker entry or the extension-host iframe.
	pub(crate) fn Match_Call(&mut self, Node: &CallExpression) {
		let Member = match &Node.callee {
			Expression::StaticMemberExpression(Each) => Each,

			_ => {
				return;
			},
		};

		if Member.property.name.as_str() != "asBrowserUri" {
			return;
		}

		if !(match &Member.object {
			Expression::Identifier(Each) => Each.name.as_str() == "FileAccess",

			_ => false,
		}) {
			return;
		}

		let Relative = match Node.arguments.first() {
			Some(Argument::StringLiteral(Each)) => {
				match Each.value.as_str() {
					Some(Each) => Each.to_string(),

					None => {
						return;
					},
				}
			},

			Some(Argument::TemplateLiteral(Each)) => {
				match (Each.expressions.is_empty(), Each.quasis.len()) {
					(true, 1) => Each.quasis[0].value.raw.as_str().to_string(),

					_ => {
						return;
					},
				}
			},

			Some(Argument::Identifier(Each)) => {
				match self.Consts.get(Each.name.as_str()) {
					Some(Each) => Each.clone(),

					None => {
						return;
					},
				}
			},

			_ => {
				return;
			},
		};

		if !IsWorkerEntry(&Relative) {
			return;
		}

		let Normalised = Spatial::Path::Slash::Fn(&Relative);

		let Trimmed = Normalised
			.strip_prefix("./")
			.unwrap_or(Normalised.as_str())
			.to_string();

		// `asBrowserUri` takes a tree-root-relative module id (`vs/...`); a
		// relative path without that prefix is resolved against this module.
		let Entry = match Trimmed.strip_prefix("vs/") {
			Some(_) => Trimmed.clone(),

			None => {
				match Resolve(self.File, &Relative) {
					Some(Each) => Each,

					None => {
						return;
					},
				}
			},
		};

		let Span = Node.span();

		self.Found.push((
			Span.start as usize,
			Span.end as usize,
			crate::Rewrite::Shapes::Program::Worker::Worker_URL_For::Fn(
				Witness().Application,
				&Entry,
			),
		));
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, CallExpression, Expression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::{
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Witness::Fn as Witness,
	},
	Resource::Worker::{
		IsWorkerEntry::Fn as IsWorkerEntry,
		Resolve::Fn as Resolve,
	},
};
use super::WorkerWorkers;
