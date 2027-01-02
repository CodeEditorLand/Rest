//! # Rewrite::Shapes::Webview::Contract::Marker_Service_Worker: the service-worker patch's marker, shared by all five of its rewrites

/// The service-worker patch's marker, shared by all five of its rewrites.
pub const Const: &str = "__LAND_DISABLE_WEBVIEW_SW__";

use regex::Regex;
