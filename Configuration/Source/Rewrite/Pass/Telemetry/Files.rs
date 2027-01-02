//! # Rewrite::Pass::Telemetry::Files: rewrite the 1DS endpoint literals under `Root` to an unreachable host and the web appender's AMD bundle subpaths to the installed 4.x layout

/// Rewrite the 1DS endpoint literals under `Root` to an unreachable host and
/// the web appender's AMD bundle subpaths to the installed 4.x layout, then
/// guard the appender's plugin-version assignment and async callback promise.
///
/// The module is parsed with OXC and only string/template literal values that
/// contain a declared endpoint or legacy bundle subpath are replaced, through
/// `Patch`; a literal that merely mentions a host in a comment or identifier
/// is not touched. The appender code fix is an exact-shape rewrite through
/// `Appender::Guard`, applied independently so a marked module compiled before
/// the guard existed is still repaired. The marker is then prepended to the
/// rewritten module (unless it already carries it, so a repair of an older
/// marked module does not double the marker).
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/platform/telemetry/common/1dsAppender.js");

	let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
		return Report::default();
	};

	let Marker_Present = Text.contains(Marker);

	let Legacy_Bundles = Text.contains("bundle/ms.core.min.js")
		|| Text.contains("bundle/ms.post.min.js");

	let Appender = crate::Rewrite::Pass::Telemetry::Appender::Guard(&Text);

	let Appender_Changed = matches!(
		&Appender,
		crate::Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			_
		)
	);

	if Marker_Present && !Legacy_Bundles && !Appender_Changed {
		return Report { Unchanged: 1, ..Report::default() };
	}

	let mut Current = match Appender {
		crate::Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

		_ => Text.to_string(),
	};

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		&Current,
		"1dsAppender.js",
	);

	if Parsed.diagnostics.has_errors() {
		println!(
			"warn\ttelemetry: {} does not parse; no telemetry rewrite was applied",
			Path.display()
		);

		return Report { Unchanged: 1, ..Report::default() };
	}

	let Edits = {
		let mut Collector = Collector { Text: &Current, Edits: Vec::new() };

		Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

		Collector.Edits
	};

	if Edits.is_empty() && !Appender_Changed {
		println!(
			"warn\ttelemetry: {} carries none of the declared 1DS endpoint or \
			 bundle-subpath literals or appender shapes; nothing was rewritten",
			Path.display()
		);

		return Report { Unchanged: 1, ..Report::default() };
	}

	if !Edits.is_empty() {
		let Ok(Rewritten) = Patch::Fn::Fn(&Current, &Edits) else {
			return Report::default();
		};

		Current = Rewritten;
	}

	let Final = match Marker_Present {
		true => Current,

		false => {
			let Ok(Marked) = Patch::Fn::Fn(
				&Current,
				&[Patch::Edit::PatchEdit {
					End: 0,

					Expected: String::new(),

					Replacement: format!("{Marker}\n"),

					Start: 0,
				}],
			) else {
				return Report::default();
			};

			Marked
		},
	};

	match Hosted::File::Writes::WriteChanged::Fn(&Path, &Final) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			Report { Written: vec![Path], Unchanged: 0, Refused: Vec::new() }
		},

		Ok(false) => Report { Unchanged: 1, ..Report::default() },

		Err(Cause) => {
			Report {
				Refused: vec![format!("{}: {Cause}", Path.display())],
				..Report::default()
			}
		},
	}
}

struct Collector<'a> {
	Text: &'a str,

	Edits: Vec<Patch::Edit::PatchEdit>,
}

impl<'a> Collector<'a> {
	fn Push(&mut self, Start: usize, End: usize, Replacement: String) {
		if let Some(Expected) = self.Text.get(Start..End) {
			self.Edits.push(Patch::Edit::PatchEdit {
				End,

				Expected: Expected.to_string(),

				Replacement,

				Start,
			});
		}
	}

	fn Replace(Value: &str) -> Option<String> {
		let mut Next = Value.to_string();

		let mut Changed = false;

		for (From, To) in Hosts.iter().chain(Subpaths.iter()) {
			if Next.contains(From) {
				Next = Next.replace(From, To);

				Changed = true;
			}
		}

		Changed.then_some(Next)
	}
}

impl<'a, 'b> Visit<'a> for Collector<'b> {
	fn visit_string_literal(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::StringLiteral<'a>,
	) {
		let Some(Value) = It.value.as_str() else {
			return;
		};

		let Some(Next) = Self::Replace(Value) else {
			return;
		};

		let Span = It.span;

		self.Push(
			Span.start as usize,
			Span.end as usize,
			Syntactic::TypeScript::Emit::String::Fn(&Next),
		);
	}

	fn visit_template_literal(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::TemplateLiteral<'a>,
	) {
		if It.expressions.is_empty() && It.quasis.len() == 1 {
			let Value = It.quasis[0].value.raw.as_str();

			if let Some(Next) = Self::Replace(Value) {
				let Span = It.span;

				self.Push(
					Span.start as usize,
					Span.end as usize,
					Syntactic::TypeScript::Emit::String::Fn(&Next),
				);
			}

			return;
		}

		walk::walk_template_literal(self, It);
	}
}

use std::path::{Path, PathBuf};

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::Allocator,
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Pass::Telemetry::{
	Hosts::Const as Hosts,
	Marker::Const as Marker,
	Report::TelemetryReportRow as Report,
	Subpaths::Const as Subpaths,
};
