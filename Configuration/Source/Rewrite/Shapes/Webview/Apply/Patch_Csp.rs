//! # Rewrite::Shapes::Webview::Apply::Patch_Csp: loosen the shell CSP so the inline bootstrap and blob assets run

/// Loosen the shell CSP so the inline bootstrap and blob assets run.
pub(crate) fn Fn(Text: &str) -> Step {
	match Text.contains(Marker_Csp) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Compiled = match Hosted::Regex::Cache::Fn(Csp_Pattern) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Step::Refused(format!(
				"webview CSP rewrite: pattern did not compile: {}",
				Cause
			));
		},
	};

	match Compiled.find(Text) {
		Some(Found) => {
			let Edit = match Syntactic::Text::Patch::Edit::PatchEdit::New(
				Text,
				Found.start(),
				Found.end(),
				Csp_Replacement,
			) {
				Ok(Each) => Each,

				Err(Cause) => {
					return Step::Refused(format!(
						"webview CSP rewrite: patch refused: {Cause:?}"
					));
				},
			};

			match Syntactic::Text::Patch::Fn::Fn(Text, &[Edit]) {
				Ok(Next) => Step::Applied(Next),

				Err(Cause) => {
					Step::Refused(format!(
						"webview CSP rewrite: patch refused: {Cause:?}"
					))
				},
			}
		},

		None => {
			Step::Refused(
				"webview CSP rewrite: CSP meta anchor is absent".to_string(),
			)
		},
	}
}

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Csp::Const as Marker_Csp,
	Patch::{
		Csp_Pattern::Const as Csp_Pattern,
		Csp_Replacement::Const as Csp_Replacement,
	},
	ServiceWorker::Step::ServiceWorkerStepEnum as Step,
};
