//! # Replace::Literal::Fn: apply the rules once, or report the absent literals

/// Apply the rules once, or report the literals that were absent.
pub fn Fn(Text: &str, Rules: &[Rule], Marker: Option<&str>) -> Outcome {
	match Marker {
		Some(Each) => {
			match Text.contains(Each) {
				true => {
					return Outcome::Unchanged;
				},

				false => {},
			}
		},

		None => {},
	}

	let mut Next = Text.to_string();

	let mut Applied = false;

	let mut Absent: Vec<String> = Vec::new();

	for Each in Rules {
		match Next.contains(&Each.Find) {
			true => {
				Next = Next.replacen(&Each.Find, &Each.With, 1);

				Applied = true;
			},

			false => {
				Absent.push(Each.Find.clone());
			},
		}
	}

	match Applied {
		true => {
			Outcome::Changed {
				Absent,

				Text: match Marker {
					Some(Each) => format!("{}\n{}", Each, Next),

					None => Next,
				},
			}
		},

		false => Outcome::Absent(Absent),
	}
}

use super::{
	Outcome::LiteralOutcomeEnum as Outcome,
	Rule::LiteralRuleRow as Rule,
};
