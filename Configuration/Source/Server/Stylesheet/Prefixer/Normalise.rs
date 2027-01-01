//! # Server::Stylesheet::Prefixer::Normalise: remove dot segments from an emitted URL
//!
//! ## Contract
//!
//! - `Fn(Path: &str) -> String`: collapses `.` and `..` segments in a URL path
//!   produced by the stylesheet prefixer, preserving a leading `/` and any
//!   leading `..` segments of a relative URL.
//!
//! ## Limits
//!
//! - Path-only: the caller passes the URL text without a query or fragment.
//! - Does not touch `data:`, `http` or protocol-relative URLs; the prefixer
//!   never calls it for those.
//!
//! Because: upstream workbench sheets write
//! `url('../../../media/code-icon.svg')` and the prefixer prepends the sheet's
//! directory. Leaving the dot segments in the emitted URL makes
//! `/Static/Application/.../media/../../../media/x` strings that consumers
//! which treat the path literally (or reject `..` segments) cannot resolve,
//! even though a browser would normalise them.

/// Collapse `.` and `..` segments in an emitted URL path.
pub(crate) fn Fn(Path:&str) -> String {

	let Absolute = Path.starts_with('/');

	let mut Parts:Vec<&str> = Vec::new();

	for Segment in Path.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				match Parts.last() {
					Some(Last) if *Last != ".." => {
						Parts.pop();
					},

					_ => {
						if !Absolute {
							Parts.push("..");
						}
					},
				}
			},

			Other => Parts.push(Other),
		}
	}

	let mut Out = String::new();

	if Absolute {
		Out.push('/');
	}

	Out.push_str(&Parts.join("/"));

	Out
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn collapses_dot_segments_in_a_bundle_relative_url() {
		assert_eq!(
			Fn(
				"../../../workbench/browser/parts/titlebar/media/../../../media/code-icon.svg"
			),

			"../../../workbench/browser/media/code-icon.svg"
		);
	}

	#[test]
	fn collapses_dot_segments_in_an_application_root_url() {
		assert_eq!(
			Fn(
				"/Static/Application/vs/workbench/browser/parts/titlebar/media/../../../media/code-icon.svg"
			),

			"/Static/Application/vs/workbench/browser/media/code-icon.svg"
		);
	}

	#[test]
	fn keeps_leading_parent_segments_and_drops_parents_above_the_root() {
		assert_eq!(Fn("../../media/./icon.svg"), "../../media/icon.svg");

		assert_eq!(Fn("/../media/icon.svg"), "/media/icon.svg");
	}
}
