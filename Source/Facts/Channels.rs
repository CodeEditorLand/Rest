//! # Facts::Channels: the IPC channels VSCode registers, read from its source
//!
//! ## What this is
//!
//! Every `registerChannel('id', handler)` call in the pinned upstream source:
//! the channel id, the handler expression (evidence), the service interface the
//! handler is built from when the text names one, the module, line, file digest
//! and side.
//!
//! ## Why it exists
//!
//! The IPC component needs the map of channels VSCode registers. Today that map
//! is hand-written in the bridge; this derivation reads it from the source
//! through OXC and writes it into redb.
//!
//! ## What it refuses
//!
//! - A file that does not parse: counted as skipped, never guessed at.
//! - A test fixture: channels registered only in tests are not part of the
//!   product.
//! - A `registerChannel` call whose first argument is not a string literal: not
//!   a declared channel id.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Layout;

/// The derived records and how much of the tree they rest on.
pub struct Outcome {
	pub Channels:Vec<Store::Channel::Type>,

	pub Scanned:usize,

	pub Skipped:usize,
}

/// Derive the registered IPC channels as store records.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<Outcome> {
	let Root = Path::new(Paths.Dependency).join(Paths.Source);

	let mut Found:Vec<Store::Channel::Type> = Vec::new();

	let mut Scanned = 0usize;

	let mut Skipped = 0usize;

	for Each in walkdir::WalkDir::new(&Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if crate::Classify::Extension::Fn(Path) != Some("ts") {
			continue;
		}

		let Relative = Path
			.strip_prefix(&Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		if Relative.contains("/test/") || Relative.starts_with("test/") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			},
		};

		let Sha = match Store::Publish::Digest(Path) {
			Ok(Each) => Each,

			Err(_) => {
				Skipped += 1;

				continue;
			},
		};

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn(&Path.to_string_lossy());

		let Parsed = Parser::new(&Allocator, &Text, Kind).parse();

		if !Parsed.diagnostics.is_empty() {
			Skipped += 1;

			continue;
		}

		Scanned += 1;

		let mut Collector = Collector { Text:&Text, Out:Vec::new() };

		Collector.visit_program(&Parsed.program);

		for mut One in Collector.Out {
			One.Module = Relative.clone();

			One.SourceSha256 = Some(Sha.clone());

			One.Side = crate::Facts::Services::Side_Of(&Relative);

			Found.push(One);
		}
	}

	Found.sort_by(|A, B| {
		(A.Id.clone(), A.Module.clone()).cmp(&(B.Id.clone(), B.Module.clone()))
	});

	Found.dedup_by(|A, B| A.Id == B.Id && A.Module == B.Module);

	Ok(Outcome { Channels:Found, Scanned, Skipped })
}

/// Collects `registerChannel('id', handler)` calls from anywhere in a module.
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Channel::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if Member.property.name == "registerChannel" {
				if let Some(Argument::StringLiteral(First)) =
					It.arguments.first()
				{
					if let Some(Id) = First.value.as_str() {
						let Target = It
							.arguments
							.get(1)
							.map(|Arg| {
								let Span = Arg.span();

								let Start =
									(Span.start as usize).min(self.Text.len());

								let End =
									(Span.end as usize).min(self.Text.len());

								self.Text[Start..End]
									.split_whitespace()
									.collect::<Vec<_>>()
									.join(" ")
							})
							.unwrap_or_default();

						let Service = First_Service(&Target);

						let Start =
							(It.span.start as usize).min(self.Text.len());

						let Line = self.Text[..Start]
							.bytes()
							.filter(|Each| *Each == b'\n')
							.count() as u32
							+ 1;

						self.Out.push(Store::Channel::Type {
							Id:Id.to_string(),

							Target:Target.chars().take(160).collect(),

							Service,

							Module:String::new(),

							Line:Some(Line),

							SourceSha256:None,

							Side:String::new(),

							Derivation:String::from("oxc:registerChannel"),
						});
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

/// The first identifier that looks like a service interface (`I[A-Z]...`) in
/// the handler text, or empty. A heuristic over the evidence text - the text is
/// stored, so a reader can re-check the guess.
fn First_Service(Target:&str) -> String {
	let Chars:Vec<char> = Target.chars().collect();

	let mut I = 0;

	while I < Chars.len() {
		let C = Chars[I];

		let Boundary =
			I == 0 || !(Chars[I - 1].is_alphanumeric() || Chars[I - 1] == '_');

		if C == 'I'
			&& Boundary
			&& I + 1 < Chars.len()
			&& Chars[I + 1].is_ascii_uppercase()
		{
			let mut J = I + 1;

			while J < Chars.len()
				&& (Chars[J].is_alphanumeric() || Chars[J] == '_')
			{
				J += 1;
			}

			return Chars[I..J].iter().collect();
		}

		I += 1;
	}

	String::new()
}
