//! # Rewrite::Shapes::Program::Apply::Fn_Values

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Contract::Place::Enum as Place;
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Shapes::Program::Boot::Live::Fn as Live;
use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;
use crate::Rewrite::Shapes::Program::Render::Describe::Fn as Describe;
use crate::Rewrite::Shapes::Program::Render::Locate::Fn as Locate;


/// Apply one program set to a module, rendering `Values` into every step's
/// program before it is placed.
pub fn Fn(
	Text:&str,

	Marker:&str,

	Steps:&[Step],

	Values:&[(&str, &str)],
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

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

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

		Edits.push(Patch::Edit::Struct {
			End,

			Expected:Text[Start..End].to_string(),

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
