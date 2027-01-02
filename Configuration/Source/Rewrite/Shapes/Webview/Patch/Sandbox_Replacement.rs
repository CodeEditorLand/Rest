//! # Rewrite::Shapes::Webview::Patch::Sandbox_Replacement: the comment that replaces the sandbox call

/// The comment that replaces the sandbox call.
pub(crate) const Const: &str =
	include_str!("../../../Webview/SandboxComment.md");

/// The fenced asset's body, stripped and trimmed once for every patch caller.
pub(crate) fn Comment() -> &'static str {
	static COMMENT: LazyLock<String> = LazyLock::new(|| {
		Hosted::Markdown::Block::FenceBody::Fn(Const).trim_end().to_string()
	});

	COMMENT.as_str()
}

use std::sync::LazyLock;

use regex::Regex;
