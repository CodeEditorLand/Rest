//! # Rewrite::Shapes::Webview::Apply::Patch_Csp

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Csp::Const as Marker_Csp;
use crate::Rewrite::Shapes::Webview::Patch::Csp_Pattern::Const as Csp_Pattern;
use crate::Rewrite::Shapes::Webview::Patch::Csp_Replacement::Const as Csp_Replacement;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;


/// Loosen the shell CSP so the inline bootstrap and blob assets run.
pub(crate) fn Fn(Text:&str) -> Step {
	match Text.contains(Marker_Csp) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Compiled = match Regex::new(Csp_Pattern) {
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
			let mut Next =
				String::with_capacity(Text.len() + Csp_Replacement.len());

			Next.push_str(&Text[..Found.start()]);

			Next.push_str(Csp_Replacement);

			Next.push_str(&Text[Found.end()..]);

			Step::Applied(Next)
		},

		None => {
			Step::Refused(
				"webview CSP rewrite: CSP meta anchor is absent".to_string(),
			)
		},
	}
}
