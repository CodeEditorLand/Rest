//! # Rewrite::Shapes::Webview::ServiceWorker::Step

use regex::Regex;


/// One step of a patch pipeline.
pub(crate) enum Enum {
	/// The marker was already present; nothing changed.
	Skipped,

	/// The patch applied and produced new text.
	Applied(String),

	/// The patch could not apply; the string names the patch and anchor.
	Refused(String),
}
