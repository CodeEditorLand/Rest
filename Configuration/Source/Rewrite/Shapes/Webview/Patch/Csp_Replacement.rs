//! # Rewrite::Shapes::Webview::Patch::Csp_Replacement

use regex::Regex;


/// The loosened CSP meta tag, carrying the marker.
pub(crate) const Const:&str = include_str!("../../../Webview/CSP.html");
