//! # Reach::Explore::Topology::Normalise: collapse .. and . in a slash path

/// Collapse `..` and `.` in a slash path without touching the filesystem.
pub(in crate::Reach::Explore) fn Fn(Path: &str) -> String {
	let mut Out: Vec<&str> = Vec::new();

	for Seg in Path.split('/') {
		match Seg {
			"" | "." => {},

			".." => {
				Out.pop();
			},

			Other => Out.push(Other),
		}
	}

	Out.join("/")
}
