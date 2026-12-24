//! # Rewrite::Shapes::Webview::Patch::Sandbox_Element_Pattern

use regex::Regex;


/// The sandbox strip's webviewElement.js anchor, as in the retired transform.
pub(crate) const Const:&str =
	r##"element\.sandbox\.add\([^)]*['\"]allow-scripts['\"][^)]*\);"##;
