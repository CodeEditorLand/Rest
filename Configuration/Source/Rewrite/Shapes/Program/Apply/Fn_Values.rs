//! # Rewrite::Shapes::Program::Apply::Fn_Values: apply one program set to a module, rendering `Values` into every step's program before it is placed

/// Apply one program set to a module, rendering `Values` into every step's
/// program before it is placed.
pub fn Fn(
	Text: &str,

	Marker: &str,

	Steps: &[Step],

	Values: &[(&str, &str)],
) -> Outcome {
	if !Marker.is_empty() && Text.contains(Marker) {
		return Outcome::AlreadyPresent;
	}

	let Alloc = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Alloc, Text, SourceType::mjs());

	if Parsed.diagnostics.has_errors() {
		return Outcome::Refused(String::from("the module does not parse"));
	}

	let mut Edits: Vec<Patch::Edit::PatchEdit> = Vec::new();

	for Step in Steps {
		let Hits = Locate(&Parsed.program, Text, &Step.Find);

		match Hits.len() {
			0 => {
				return Outcome::Absent(Describe(&Step.Find));
			},

			1 => {},

			More => {
				return Outcome::Ambiguous(Describe(&Step.Find), More);
			},
		}

		let (Start, End) = Hits[0];

		let Anchor = match Step.Place {
			Place::Wrap => &Text[Start..End],

			Place::Replace => Text[Start..End].trim_end().trim_end_matches(';'),

			_ => "",
		};

		let Program =
			Render_Program(&Live(Step.Path, Step.Program), Anchor, Values);

		let (Start, End, Replacement) = match Step.Place {
			Place::Prepend => (0usize, 0usize, format!("{}\n", Program)),

			Place::Before => (Start, Start, format!("{}\n", Program)),

			Place::After => (End, End, format!("\n{}", Program)),

			Place::Wrap => {
				(
					Start,
					End,
					Program.trim_end().trim_end_matches(';').to_string(),
				)
			},

			Place::Replace => (Start, End, Program.trim_end().to_string()),
		};

		Edits.push(Patch::Edit::PatchEdit {
			End,

			Expected: Text[Start..End].to_string(),

			Replacement,

			Start,
		});
	}

	match Patch::Fn::Fn(Text, &Edits) {
		Ok(Each) => Outcome::Rewritten(Each),

		Err(Each) => {
			Outcome::Refused(format!("the program patch was refused: {Each:?}"))
		},
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::{
	Boot::Live::Fn as Live,
	Contract::{
		Find::ContractFind as Find,
		Outcome::ContractOutcomeEnumType as Outcome,
		Place::ContractPlace as Place,
		Step::ContractStepRow as Step,
	},
	Render::{
		Describe::Fn as Describe,
		Locate::Fn as Locate,
		Render_Program::Fn as Render_Program,
	},
};
