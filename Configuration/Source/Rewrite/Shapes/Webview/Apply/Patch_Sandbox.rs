//! # Rewrite::Shapes::Webview::Apply::Patch_Sandbox


/// Replace the sandbox call with the explanatory comment.
pub(crate) fn Fn(Text:&str, Pattern:&str, Label:&str) -> Step {
	match Text.contains(Marker_Sandbox) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Replacement = Hosted::Markdown::Block::FenceBody::Fn(Sandbox_Replacement);

	let Comment = Replacement.trim_end();

	let Compiled = match Regex::new(Pattern) {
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
			let mut Next = String::with_capacity(Text.len() + Comment.len());

			Next.push_str(&Text[..Found.start()]);

			Next.push_str(Comment);

			Next.push_str(&Text[Found.end()..]);

			Step::Applied(Next)
		},

		None => {
			Step::Refused(format!(
				"webview sandbox strip ({}): sandbox call anchor is absent",
				Label
			))
		},
	}
}

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Sandbox::Const as Marker_Sandbox;
use crate::Rewrite::Shapes::Webview::Patch::Sandbox_Replacement::Const as Sandbox_Replacement;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;
