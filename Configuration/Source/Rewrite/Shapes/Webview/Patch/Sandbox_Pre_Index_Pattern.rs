//! # Rewrite::Shapes::Webview::Patch::Sandbox_Pre_Index_Pattern

use regex::Regex;


/// The sandbox strip's pre/index.html anchor, as in the retired transform.
pub(crate) const Const:&str = r##"newFrame\.setAttribute\(\s*['"]sandbox['"]\s*,\s*Array\.from\(sandboxRules\)\.join\(\s*['"] ['"]\s*\)\s*,?\s*\)\s*;"##;
