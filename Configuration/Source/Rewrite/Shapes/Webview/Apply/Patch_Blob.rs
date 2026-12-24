//! # Rewrite::Shapes::Webview::Apply::Patch_Blob

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Blob::Const as Marker_Blob;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Blob_Script::Fn as Blob_Script;


/// Inject the blob-URL rewrite script before the closing `</body>`.
pub(crate) fn Fn(Text:&str) -> Step {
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

	let mut Next = String::with_capacity(Text.len() + Blob.len() + 2);

	Next.push_str(&Text[..At]);

	Next.push('\n');

	Next.push_str(&Blob);

	Next.push('\n');

	Next.push_str(&Text[At..]);

	Step::Applied(Next)
}
