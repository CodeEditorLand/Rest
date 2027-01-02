//! # Rewrite::Pass::Telemetry::Subpaths: the 1DS browser bundle subpaths the installed `@microsoft/1ds-core-js` / `@microsoft/1ds-post-js` 4.x layout actually ships

/// The 1DS browser bundle subpaths the installed `@microsoft/1ds-core-js` /
/// `@microsoft/1ds-post-js` 4.x layout actually ships.
///
/// The compiled `1dsAppender.js` asks `importAMDNodeModule` for the legacy 3.x
/// paths `bundle/ms.core.min.js` / `bundle/ms.post.min.js`; in 4.4.8 the
/// bundles live under `bundle/es5/` (`bundle/es5/ms.core.min.js`,
/// `bundle/es5/ms.post.min.js`). Rewriting the two literals keeps the web
/// appender's `importAMDNodeModule` requests resolvable against the placed
/// package. The Node branch (`import('@microsoft/1ds-core-js')`) is untouched.
pub(crate) const Const: &[(&str, &str)] = &[
	("bundle/ms.core.min.js", "bundle/es5/ms.core.min.js"),
	("bundle/ms.post.min.js", "bundle/es5/ms.post.min.js"),
];

use std::path::{Path, PathBuf};
