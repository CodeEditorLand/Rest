//! # Rewrite::Shapes::Webview::Apply::Patch_Sandbox: replace the sandbox call with the explanatory comment

/// Replace the sandbox call with the explanatory comment.
pub(crate) fn Fn(Text: &str, Pattern: &str, Label: &str) -> Step {
	match Text.contains(Marker_Sandbox) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Comment = Sandbox_Comment();

	let Compiled = match Hosted::Regex::Cache::Fn(Pattern) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Step::Refused(format!(
				"webview sandbox strip ({}): pattern did not compile: {}",
				Label, Cause
			));
		},
	};

	match Compiled.find(Text) {
		Some(Found) => {
			let Edit = match Syntactic::Text::Patch::Edit::PatchEdit::New(
				Text,
				Found.start(),
				Found.end(),
				Comment,
			) {
				Ok(Each) => Each,

				Err(Cause) => {
					return Step::Refused(format!(
						"webview sandbox strip ({}): patch refused: {Cause:?}",
						Label
					));
				},
			};

			match Syntactic::Text::Patch::Fn::Fn(Text, &[Edit]) {
				Ok(Next) => Step::Applied(Next),

				Err(Cause) => {
					Step::Refused(format!(
						"webview sandbox strip ({}): patch refused: {Cause:?}",
						Label
					))
				},
			}
		},

		None => {
			Step::Refused(format!(
				"webview sandbox strip ({}): sandbox call anchor is absent",
				Label
			))
		},
	}
}

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Sandbox::Const as Marker_Sandbox,
	Patch::Sandbox_Replacement::Comment as Sandbox_Comment,
	ServiceWorker::Step::ServiceWorkerStepEnum as Step,
};
