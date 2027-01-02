//! # Fact::Upstream::Contribution::Projection::Test::Support::Sample: sample contribution facts for the projection tests

pub fn Fn() -> Value {
	serde_json::json!({
		"ConfigurationKeys": [],
		"Extensions": [
			{
				"ActivationEvents": ["onCommand:publisher.sample.run", "onView:sample.view"],
				"Commands": ["publisher.sample.run", "publisher.sample.onlyManifest"],
				"ConfigurationDefaults": [],
				"Configurations": [
					{
						"Default": "hello",
						"Description": "Sample setting",
						"Key": "sample.setting",
						"Scope": "window",
						"Type": "string"
					}
				],
				"ID": "publisher.sample",
				"Keybindings": [
					{
						"Command": "publisher.sample.run",
						"Key": "ctrl+shift+r",
						"Platform": "",
						"When": "editorTextFocus"
					}
				],
				"Menus": [
					{
						"Command": "publisher.sample.run",
						"Group": "navigation",
						"Menu": "editor/context",
						"When": "resourceScheme == 'file'"
					}
				],
				"ViewContainers": [{ "ID": "sample.container" }],
				"Views": [
					{
						"Container": "sample.container",
						"ID": "sample.view",
						"Name": "Sample",
						"When": "sample.enabled"
					}
				]
			}
		],
		"Schema": "Land.VSCodeContributions/1",
		"ViewContainers": [],
		"Views": []
	})
}

use serde_json::Value;
