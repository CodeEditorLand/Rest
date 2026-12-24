//! # Rewrite::Resource::Worker::Resolve

use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::NewExpression;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_new_expression;
use oxc_span::GetSpan;

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Contract::Witness::Fn as Witness;
use crate::Patch;


/// Resolve a relative worker entry against the module that names it.
pub(crate) fn Fn(File:&str, Relative:&str) -> Option<String> {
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

	let Directory = File.replace('\\', "/");

	let Directory = match Directory.rfind('/') {
		Some(Each) => Directory[..Each].to_string(),

		None => String::new(),
	};

	let mut Segments:Vec<&str> = Vec::new();

	// `Join!` renders the host separator; the segments below are split on
	// `/`, so normalise the joined text before splitting.
	let Joined = Join!(Directory, Path);

	let Joined = Joined.replace('\\', "/");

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
