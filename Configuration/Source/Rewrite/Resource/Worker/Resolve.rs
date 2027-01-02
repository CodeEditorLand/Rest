//! # Rewrite::Resource::Worker::Resolve: resolve a relative worker entry against the module that names it

/// Resolve a relative worker entry against the module that names it.
pub(crate) fn Fn(File: &str, Relative: &str) -> Option<String> {
	let Path = Relative.split('?').next().unwrap_or("");

	let Path = match Path.strip_suffix(".ts") {
		Some(Each) => format!("{}.js", Each),

		None => {
			match Path.strip_suffix(".tsx") {
				Some(Each) => format!("{}.js", Each),

				None => Path.to_string(),
			}
		},
	};

	let Directory = Spatial::Path::Slash::Fn(File);

	let Directory = match Directory.rfind('/') {
		Some(Each) => Directory[..Each].to_string(),

		None => String::new(),
	};

	let mut Segments: Vec<&str> = Vec::new();

	// `Join!` renders the host separator; the segments below are split on
	// `/`, so normalise the joined text before splitting.
	let Joined = Join!(Directory, Path);

	let Joined = Spatial::Path::Slash::Fn(&Joined);

	for Each in Joined.split('/') {
		match Each {
			"" | "." => {},

			".." => {
				Segments.pop();
			},

			_ => Segments.push(Each),
		}
	}

	let Joined = Segments.join("/");

	let Trimmed = match Joined.strip_prefix("out/") {
		Some(After) => After.to_string(),

		None => {
			match Joined.find("/out/") {
				Some(Each) => Joined[Each + "/out/".len()..].to_string(),

				None => {
					match Joined.find("Target/Microsoft/VSCode") {
						Some(Each) => {
							let After = &Joined
								[Each + "Target/Microsoft/VSCode".len()..];

							match After.find('/') {
								Some(At) => After[At + 1..].to_string(),

								None => After.to_string(),
							}
						},

						None => Joined,
					}
				},
			}
		},
	};

	match Trimmed.is_empty() {
		true => None,

		false => Some(Trimmed),
	}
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
