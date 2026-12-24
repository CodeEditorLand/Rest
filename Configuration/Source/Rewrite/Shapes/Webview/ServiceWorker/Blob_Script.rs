//! # Rewrite::Shapes::Webview::ServiceWorker::Blob_Script


/// The blob-URL rewrite script wrapped in its marker comment and `<script>`.
pub(crate) fn Fn() -> String {
	format!("{}\n<script>\n{}</script>", Marker_Blob, Blob_Program())
}

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Blob::Const as Marker_Blob;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Blob_Program::Fn as Blob_Program;
