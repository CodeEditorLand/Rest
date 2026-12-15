//! # Facts::StateFamilies: the VSCode state enums, as families
//!
//! ## What this is
//!
//! Every `const enum` in the pinned upstream source whose name ends with
//! `State`, `Phase`, `Kind`, `Reason`, `Mode` or `Constants`: its name, module
//! (repo-relative path), declaration line and member names.
//!
//! ## Why it exists
//!
//! The state families are the vocabulary the machine model speaks; deriving
//! them from source lets `Every_State_Enum_Is_Modelled` compare the
//! `StateFamily` table against the source instead of trusting a hand list.
//!
//! ## What it refuses
//!
//! - A non-const enum: not a state family.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use oxc_ast::ast::TSEnumDeclaration;
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the state enums from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::StateFamily::Type> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::StateFamily::Type>,
}

/// A family name ends with one of the state-vocabulary suffixes.
fn Wanted(Name:&str) -> bool {
	["State", "Phase", "Kind", "Reason", "Mode", "Constants"]
		.iter()
		.any(|Suffix| Name.ends_with(Suffix))
}

impl<'a> Collector<'a> {
	fn Slice(&self, Start:u32, End:u32) -> &'a str {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		&self.Text[From..To]
	}

	fn Line(&self, Offset:u32) -> u32 {
		let At = (Offset as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_ts_enum_declaration(&mut self, It:&TSEnumDeclaration<'a>) {
		let Name = It.id.name.as_str();

		if It.r#const && Wanted(Name) {
			let Members:Vec<String> = It
				.body
				.members
				.iter()
				.map(|Each| {
					let Text = self.Slice(Each.span().start, Each.span().end);

					Text.split('=')
						.next()
						.unwrap_or("")
						.trim()
						.trim_end_matches(',')
						.trim()
						.to_string()
				})
				.filter(|Each| !Each.is_empty())
				.collect();

			self.Out.push(Store::StateFamily::Type {
				Name:Name.to_string(),

				Module:String::new(),

				Line:self.Line(It.span.start),

				Members,
			});
		}

		walk::walk_ts_enum_declaration(self, It);
	}
}
