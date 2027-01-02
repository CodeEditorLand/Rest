//! # Test::SurfaceFact::Surface::ContributionCollectorReadsManifestContributions: a manifest's command and configuration contributions become surface rows with the extension owner and `Upstream` provider

/// A manifest's command and configuration contributions become surface rows
/// with the extension owner and `Upstream` provider.
#[test]
pub fn Fn() {
	let Manifest: serde_json::Value = serde_json::from_str(
		r#"{
			"contributes": {
				"commands": [
					{ "command": "land.hello", "title": "Hello" }
				],
				"configuration": {
					"land.enabled": { "type": "boolean" }
				}
			}
		}"#,
	)
	.expect("manifest parses");

	let Rows = LibraryRest::Fact::Surface::Contribution::From(
		&Manifest,
		"publisher.demo",
		"extensions/demo/package.json",
	);

	assert!(
		Rows.iter()
			.any(|Each| Each.Key == "publisher.demo:commands:land.hello"),
		"the contributed command is a surface: {:?}",
		Rows.iter().map(|Each| &Each.Key).collect::<Vec<_>>()
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Key == "publisher.demo:configuration:land.enabled"
		}),
		"the configuration key is a surface"
	);

	assert!(Rows.iter().all(|Each| Each.Owner == "publisher.demo"));

	assert!(Rows.iter().all(|Each| Each.Provider == "Upstream"));
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Support::Text::Const as Text;
