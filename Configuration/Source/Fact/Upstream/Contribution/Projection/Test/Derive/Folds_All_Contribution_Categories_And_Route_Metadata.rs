//! # Fact::Upstream::Contribution::Projection::Test::Derive::Folds_All_Contribution_Categories_And_Route_Metadata: derive test: folds all contribution categories and route metadata

#[test]
pub fn Fn() {
	let Model = Derive::Fn(
		&Sample::Fn(),
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&Sample_Routes::Fn(),
	)
	.expect("derive projection");

	let Run = Model
		.Commands
		.iter()
		.find(|Each| Each.ID == "publisher.sample.run")
		.expect("manifest and source command");

	assert_eq!(Run.Side, "browser");

	assert_eq!(Run.Handler_Key, "RunSample");

	assert_eq!(Run.Arguments, "RunSample");

	assert!(Run.Routed);

	assert_eq!(Run.Owner, "Mountain");

	assert_eq!(Run.Source_Owner, "publisher.sample");

	assert_eq!(Run.Source, "Route");

	assert_eq!(Run.Dispatch, "Native");

	assert_eq!(Run.Reply, "Reply");

	assert_eq!(Run.Route_Owner, "Mountain");

	assert_eq!(Run.Reason, "");

	assert_eq!(Run.Modules.len(), 2);

	assert_eq!(Run.Manifest_Owners, vec!["publisher.sample"]);

	assert_eq!(
		Run.Enablement,
		vec!["editorTextFocus", "resourceScheme == 'file'"]
	);

	assert_eq!(Run.Menus.len(), 2);

	assert!(Run.Menus.iter().all(|Index| {
		Model.Menus[*Index].Command == "publisher.sample.run"
	}));

	assert_eq!(Run.Keybindings.len(), 2);

	assert!(Run.Keybindings.iter().all(|Index| {
		Model.Keybindings[*Index].Command == "publisher.sample.run"
	}));

	assert_eq!(Run.Views.len(), 1);

	assert_eq!(Model.Views[Run.Views[0]].ID, "sample.view");

	assert_eq!(Run.Menu_Count, 2);

	assert_eq!(Run.Keybinding_Count, 2);

	assert_eq!(Run.Activation_Count, 1);

	assert!(
		Model
			.Commands
			.iter()
			.any(|Each| Each.ID == "publisher.sample.onlyManifest")
	);

	assert_eq!(Model.Configurations.len(), 1);

	assert!(Model.Configurations[0].Has_Default);

	assert_eq!(Model.Views.len(), 1);

	assert_eq!(Model.Activations.len(), 2);

	assert!(!Model.When_Clauses.is_empty());

	assert!(!Model.Digest.is_empty());

	assert!(Model.Findings.iter().all(|Each| Each.Severity == "Warning"));
}

use super::super::{
	super::Derive,
	Support::{
		Sample,
		Sample_Commands,
		Sample_Keybindings,
		Sample_Menus,
		Sample_Routes,
	},
};
