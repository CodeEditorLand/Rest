//! # Extension::Packages::Runtime_Edges: the pnpm `packageExtensions` runtime-only edges
//!
//! ## Contract
//!
//! - `Fn() -> Vec<(String, String)>`: the extra `dependencies` that
//!   `pnpm-workspace.yaml` `packageExtensions` adds to published extension
//!   manifests, as sorted `(name, range)` pairs.
//! - `MUST` read `pnpm-workspace.yaml` from the workspace root (the working
//!   directory first, then the compile-time crate root) so pnpm install and
//!   runtime placement cannot disagree about a runtime-only edge.
//!
//! ## Limits
//! - Parses the block-map subset `packageExtensions` uses (nested maps of
//!   scalars) line by line from the full text read through
//!   `Hosted::File::Reads::Read`; an absent, unreadable or non-UTF-8 file, or
//!   a missing block, contributes no edges.
//! - Only the `dependencies` map of each extension is read; pnpm's other
//!   extension keys (`peerDependencies`, `optionalDependencies`) are not
//!   placement requirements.

/// The runtime-only edges declared by pnpm's `packageExtensions`.
pub(crate) fn Fn() -> Vec<(String, String)> {
	for Candidate in [
		"pnpm-workspace.yaml",
		concat!(env!("CARGO_MANIFEST_DIR"), "/../../pnpm-workspace.yaml"),
	] {
		let Ok(Text) =
			Hosted::File::Reads::Read::Fn(std::path::Path::new(Candidate))
		else {
			continue;
		};

		let Some(Out) = Parse_Reader(Text.as_bytes()) else {
			continue;
		};

		if !Out.is_empty() {
			return Out;
		}
	}

	Vec::new()
}
	Vec::new()
}

/// Extract every `packageExtensions.<package>.dependencies` pair from the YAML
/// block-map subset.
pub(crate) fn Parse(Text: &str) -> Vec<(String, String)> {
	Parse_Reader(Text.as_bytes()).unwrap_or_default()
}

/// Extract the pairs from a line reader; a read error (including non-UTF-8
/// input) rejects the candidate (`None`).
fn Parse_Reader<Source: std::io::BufRead>(
	Source: Source,
) -> Option<Vec<(String, String)>> {
	let mut Out: Vec<(String, String)> = Vec::new();

	let mut In_Extensions = false;

	let mut Extensions_Indent = 0usize;

	let mut In_Dependencies = false;

	let mut Dependencies_Indent = 0usize;

	for Raw in Source.lines() {
		let Ok(Raw) = Raw else {
			return None;
		};

		let Line = Raw.trim_end();

		let Trimmed = Line.trim_start();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Indent = Line.len() - Trimmed.len();

		if !In_Extensions {
			if Trimmed == "packageExtensions:" {
				In_Extensions = true;

				Extensions_Indent = Indent;
			}

			continue;
		}

		if Indent <= Extensions_Indent {
			In_Extensions = false;

			In_Dependencies = false;

			continue;
		}

		if In_Dependencies {
			if Indent > Dependencies_Indent {
				if let Some((Key, Range)) = Pair(Trimmed) {
					if !Out.iter().any(|(Known, _)| Known == &Key) {
						Out.push((Key, Range));
					}
				}

				continue;
			}

			In_Dependencies = false;
		}

		if Trimmed == "dependencies:" {
			In_Dependencies = true;

			Dependencies_Indent = Indent;
		}
	}

	Out.sort();

	Some(Out)
}

/// One `key: value` scalar line, with optional matching quotes removed.
fn Pair(Line: &str) -> Option<(String, String)> {
	let (Key, Value) = Line.split_once(':')?;

	let Key = Unquote(Key.trim());

	let Value = Unquote(Value.trim());

	if Key.is_empty() || Value.is_empty() {
		return None;
	}

	Some((Key.to_string(), Value.to_string()))
}

fn Unquote(Text: &str) -> &str {
	if Text.len() >= 2 {
		let Bytes = Text.as_bytes();

		if (Bytes[0] == b'"' && Bytes[Text.len() - 1] == b'"')
			|| (Bytes[0] == b'\'' && Bytes[Text.len() - 1] == b'\'')
		{
			return &Text[1..Text.len() - 1];
		}
	}

	Text
}

#[cfg(test)]
mod Tests {
	use super::Parse;

	#[test]
	fn parses_nested_package_extension_dependencies() {
		let Text = [
			"packages:",
			"    - \"Element/**\"",
			"packageExtensions:",
			"    \"@vscode/extension-telemetry\":",
			"        dependencies:",
			"            \"@microsoft/applicationinsights-common\": \"3.4.8\"",
			"        peerDependencies:",
			"            \"ignored\": \"1.0.0\"",
			"linkWorkspacePackages: deep",
		]
		.join("\n");

		assert_eq!(
			Parse(&Text),
			vec![(
				String::from("@microsoft/applicationinsights-common"),
				String::from("3.4.8")
			)]
		);
	}

	#[test]
	fn ignores_files_without_package_extensions() {
		assert!(Parse("packages:\n    - \"Element/**\"\n").is_empty());
	}

	#[test]
	fn parse_reader_matches_text_and_rejects_invalid_utf8() {
		let Text = [
			"packageExtensions:",
			"    \"@scope/pkg\":",
			"        dependencies:",
			"            \"left-pad\": \"^1.0.0\"",
			"            \"right-pad\": \"^2.0.0\"",
		]
		.join("\n");

		assert_eq!(
			super::Parse_Reader(Text.as_bytes()).expect("reader"),
			Parse(&Text)
		);

		assert!(super::Parse_Reader([0xFFu8, 0xFE].as_slice()).is_none());
	}
}
