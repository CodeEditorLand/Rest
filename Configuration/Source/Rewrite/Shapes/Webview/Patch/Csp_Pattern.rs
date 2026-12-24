//! # Rewrite::Shapes::Webview::Patch::Csp_Pattern


/// The CSP `<meta>` anchor, as in the retired transform.
pub(crate) const Const:&str =
	r##"<meta\b[^>]*http-equiv\s*=\s*["']Content-Security-Policy["'][^>]*>"##;

use regex::Regex;
