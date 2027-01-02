//! # Rewrite::Shapes::Webview::Apply::Patch_Blob: inject the blob-URL rewrite script before the closing `</body>`

/// Inject the blob-URL rewrite script before the closing `</body>`.
pub(crate) fn Fn(Text: &str) -> Step {
	match Text.contains(Marker_Blob) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let At = match Text.rfind("</body>") {
		Some(Each) => Each,

		None => {
			return Step::Refused(
				"webview blob URL rewrite: closing </body> anchor is absent"
					.to_string(),
			);
		},
	};

	let Blob = Blob_Script();

	let Edit = match Syntactic::Text::Patch::Edit::PatchEdit::New(
		Text,
		At,
		At,
		format!("\n{Blob}\n"),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Step::Refused(format!(
				"webview blob URL rewrite: patch refused: {Cause:?}"
			));
		},
	};

	match Syntactic::Text::Patch::Fn::Fn(Text, &[Edit]) {
		Ok(Next) => Step::Applied(Next),

		Err(Cause) => {
			Step::Refused(format!(
				"webview blob URL rewrite: patch refused: {Cause:?}"
			))
		},
	}
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Blob::Const as Marker_Blob,
	ServiceWorker::{
		Blob_Script::Fn as Blob_Script,
		Step::ServiceWorkerStepEnum as Step,
	},
};
