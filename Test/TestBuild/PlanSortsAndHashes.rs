//! # Test::TestBuild::PlanSortsAndHashes: discovery is sorted, classified, hashed and de-duplicated
//!
//! Discovery is sorted, classified, hashed and de-duplicated.

use LibraryRest::Test::Build::Plan;

use super::Support;

#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Upstream = Support::Synthetic_Upstream(Directory.path());

	let Source = Upstream.join("src").to_string_lossy().into_owned();

	let Exclude = LibraryRest::Test::Gate::Exclude::Fn();

	let Plan = Plan::Fn(&Source, &["vs/x/test".to_string()], &Exclude)
		.expect("plan synthetic root");

	let Sources: Vec<&str> =
		Plan.Entries.iter().map(|Each| Each.Relative.as_str()).collect();

	let mut Sorted = Sources.clone();

	Sorted.sort();

	assert_eq!(Sources, Sorted, "entries are sorted by relative source");

	let Test = Plan
		.Entries
		.iter()
		.find(|Each| Each.Relative == "vs/x/test/common/a.test.ts")
		.expect("test entry");

	assert!(Test.Compile && Test.Test);

	assert_eq!(Test.Module.as_deref(), Some("vs/x/test/common/a.test"));

	assert_eq!(Test.Output, "vs/x/test/common/a.test.js");

	assert_eq!(Test.Source_Bytes, std::fs::metadata(&Test.Path).unwrap().len());

	assert_eq!(
		Test.Source_SHA256,
		Hosted::Digest::Bytes::Fn(&std::fs::read(&Test.Path).unwrap())
	);

	let Helper = Plan
		.Entries
		.iter()
		.find(|Each| Each.Relative == "vs/x/test/common/helper.ts")
		.expect("helper entry");

	assert!(Helper.Compile && !Helper.Test);

	assert_eq!(Helper.Module, None);

	let CSS = Plan
		.Entries
		.iter()
		.find(|Each| Each.Relative == "vs/x/test/common/a.css")
		.expect("css carried");

	assert!(CSS.Carried && !CSS.Compile && !CSS.Test);

	assert_eq!(CSS.Output, "vs/x/test/common/a.css");

	let Fixture = Plan
		.Entries
		.iter()
		.find(|Each| Each.Relative == "vs/x/test/common/fixtures/widget.tsx")
		.expect("fixture tsx carried");

	assert!(Fixture.Carry_Fixture && !Fixture.Compile);

	assert_eq!(Fixture.Output, "vs/x/test/common/fixtures/widget.tsx");

	assert!(
		!Plan
			.Entries
			.iter()
			.any(|Each| Each.Relative.contains("integrationTest")),
		"integration tests are excluded"
	);

	assert!(
		!Plan.Entries.iter().any(|Each| Each.Relative.contains("node_modules")),
		"node_modules is excluded"
	);

	let Digest = Plan::Digest(&Plan, "config-a");

	assert_eq!(Digest, Plan::Digest(&Plan, "config-a"));

	assert_ne!(Digest, Plan::Digest(&Plan, "config-b"));

	// Overlapping roots collapse to the covering root and compile once.
	let Overlapping =
		vec!["vs/x/test/common".to_string(), "vs/x/test".to_string()];

	let Once =
		Plan::Fn(&Source, &Overlapping, &Exclude).expect("overlapping plan");

	assert_eq!(Once.Roots, vec!["vs/x/test".to_string()]);

	assert_eq!(Once.Entries.len(), Plan.Entries.len());

	assert_eq!(Plan::Digest(&Once, "config-a"), Digest);

	// A root that does not exist is refused.
	assert!(
		Plan::Fn(&Source, &["vs/missing/test".to_string()], &Exclude).is_err()
	);
}
