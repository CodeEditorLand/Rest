//! # Rewrite::Shapes::Webview::Apply::Patch_Csp

/// Loosen the shell CSP so the inline bootstrap and blob assets run.
pub(crate) fn Fn(Text:&str) -> Step {

	match Text.contains(Marker_Csp) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Compiled = match Compiled_Pattern.as_ref() {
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
			let Edit = match Syntactic::Text::Patch::Edit::Struct::New(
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

/// The CSP pattern compiled once per process instead of on every shell rewrite.
static Compiled_Pattern:LazyLock<Result<Regex, String>> = LazyLock::new(|| {
	Regex::new(Csp_Pattern).map_err(|Cause| Cause.to_string())
});

use std::sync::LazyLock;

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Csp::Const as Marker_Csp,
	Patch::{
		Csp_Pattern::Const as Csp_Pattern,
		Csp_Replacement::Const as Csp_Replacement,
	},
	ServiceWorker::Step::Enum as Step,
};
