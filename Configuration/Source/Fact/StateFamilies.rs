//! # Fact::StateFamilies: the VSCode state enums, as families
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> Vec<Store::StateFamily::Type>`: every `const
//!   enum` whose name ends with `State`, `Phase`, `Kind`, `Reason`, `Mode` or
//!   `Constants`, with member names, line and name.
//! - `MUST` record members as the text before `=` trimmed of whitespace and a
//!   trailing comma, dropping empty names (mechanism: `Slice` + filter).
//! - Refuses a non-const enum or a name with no state suffix by emitting no row
//!   (mechanism: condition guard `It.r#const && Wanted`).
//!
//! ## Limits
//!
//! - Does not filter test fixtures.
//! - Leaves `Module` empty for the scan to fill.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: the state families are the vocabulary the machine model speaks;
//! deriving them from source lets `Every_State_Enum_Is_Modelled` compare the
//! table against the source instead of trusting a hand list.

use oxc_ast::ast::TSEnumDeclaration;
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the state enums from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::StateFamily::Type> {
	let mut Collector = Collector { Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects const state enums whose names carry a state suffix.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The state families collected so far.
	Out:Vec<Store::StateFamily::Type>,
}

/// A family name ends with one of the state-vocabulary suffixes.
fn Wanted(Name:&str) -> bool {
	["State", "Phase", "Kind", "Reason", "Mode", "Constants"]
		.iter()
		.any(|Suffix| Name.ends_with(Suffix))
}

impl<'a> Collector<'a> {
	/// The source slice `Start..End`, clamped to the text length.
	fn Slice(&self, Start:u32, End:u32) -> &'a str {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		&self.Text[From..To]
	}

	/// The 1-based line at `Offset`.
	fn Line(&self, Offset:u32) -> u32 {
		let At = (Offset as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	/// Record a const enum whose name has a state suffix.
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
				Line:self.Line(It.span.start),

				Members,

				Module:String::new(),

				Name:Name.to_string(),
			});
		}

		walk::walk_ts_enum_declaration(self, It);
	}
}
