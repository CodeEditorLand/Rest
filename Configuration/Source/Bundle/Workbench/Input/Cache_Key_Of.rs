//! # Bundle::Workbench::Input::Cache_Key_Of: the request cache key
//!
//! ## Contract
//!
//! - `Fn(&Request, &str) -> String`: the cache key of one request over its
//!   source digest and bundle options.
//!
//! ## Limits
//!
//! - It is a digest of the request fields, not of the output bytes.

/// The cache key of one request over its source digest and bundle options.
pub(in crate::Bundle::Workbench) fn Fn(
	Request:&Request,

	Source_Digest:&str,
) -> String {
	let Defines = Request
		.Defines
		.iter()
		.map(|(Key, Value)| format!("{Key}={}", Value))
		.collect::<Vec<_>>()
		.join(",");

	let Text = [
		Source_Digest.to_string(),
		Request.BuildId.clone(),
		Request.Profile.clone(),
		Request.Route.clone(),
		Request.Variant.clone(),
		Request.Mode.clone(),
		Request.Entry.clone(),
		Request.BaseUrl.clone(),
		Request.Minify.unwrap_or(false).to_string(),
		Request.Shims.join(","),
		Request.Overlays.join(","),
		Defines,
	]
	.join("\u{1f}");

	Bytes::Fn(Text.as_bytes())
}

use crate::Bundle::Manifest::Hash::Bytes;
use crate::Bundle::Manifest::Model::Request::Struct as Request;
