//! # Rewrite::Pass::Telemetry::Files

/// Rewrite the 1DS endpoint literals under `Root` to an unreachable host.
///
/// The module is parsed with OXC and only string/template literal values that
/// contain a declared endpoint are replaced, through `Patch`; a literal that
/// merely mentions a host in a comment or identifier is not touched. The
/// marker is then prepended to the rewritten module.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/platform/telemetry/common/1dsAppender.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		&Text,
		"1dsAppender.js",
	);

	if Parsed.diagnostics.has_errors() {
		println!(
			"warn\ttelemetry: {} does not parse; no endpoint was rewritten",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let mut Collector = Collector { Text:&Text, Edits:Vec::new() };

	Collector.visit_program(&Parsed.program);

	if Collector.Edits.is_empty() {
		println!(
			"warn\ttelemetry: {} carries none of the declared 1DS endpoint \
			 literals; no endpoint was rewritten",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Ok(Rewritten) = Patch::Fn::Fn(&Text, &Collector.Edits) else {
		return Report::default();
	};

	let Ok(Next) = Patch::Fn::Fn(
		&Rewritten,
		&[Patch::Edit::Struct {
			End:0,

			Expected:String::new(),

			Replacement:format!("{Marker}\n"),

			Start:0,
		}],
	) else {
		return Report::default();
	};

	if std::fs::write(&Path, Next).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}

struct Collector<'a> {
	Text:&'a str,

	Edits:Vec<Patch::Edit::Struct>,
}

impl<'a> Collector<'a> {
	fn Push(&mut self, Start:usize, End:usize, Replacement:String) {
		if let Some(Expected) = self.Text.get(Start..End) {
			self.Edits.push(Patch::Edit::Struct {
				End,

				Expected:Expected.to_string(),

				Replacement,

				Start,
			});
		}
	}

	fn Replace(Value:&str) -> Option<String> {
		let mut Next = Value.to_string();

		let mut Changed = false;

		for (From, To) in Hosts {
			if Next.contains(From) {
				Next = Next.replace(From, To);

				Changed = true;
			}
		}

		Changed.then_some(Next)
	}
}

impl<'a> Visit<'a> for Collector<'_> {
	fn visit_string_literal(&mut self, It:&oxc_ast::ast::StringLiteral<'a>) {
		let Some(Value) = It.value.as_str() else {
			return;
		};

		let Some(Next) = Self::Replace(Value) else {
			return;
		};

		let Ok(Literal) = serde_json::to_string(&Next) else {
			return;
		};

		let Span = It.span;

		self.Push(Span.start as usize, Span.end as usize, Literal);
	}

	fn visit_template_literal(
		&mut self,
		It:&oxc_ast::ast::TemplateLiteral<'a>,
	) {
		if It.expressions.is_empty() && It.quasis.len() == 1 {
			let Value = It.quasis[0].value.raw.as_str();

			if let Some(Next) = Self::Replace(Value) {
				if let Ok(Literal) = serde_json::to_string(&Next) {
					let Span = It.span;

					self.Push(Span.start as usize, Span.end as usize, Literal);
				}
			}

			return;
		}

		walk::walk_template_literal(self, It);
	}
}

use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_ast_visit::{Visit, walk};

use crate::{
	Patch,
	Rewrite::Pass::Telemetry::{
		Hosts::Const as Hosts,
		Marker::Const as Marker,
		Report::Struct as Report,
	},
};
