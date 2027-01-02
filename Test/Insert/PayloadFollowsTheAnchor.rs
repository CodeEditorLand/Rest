//! # Test::Insert::PayloadFollowsTheAnchor: the payload lands after the anchor under a marker that names the operation and stamps the payload fingerprint

/// The payload lands after the anchor under a marker that names the
/// operation and stamps the payload fingerprint.
#[test]
pub fn Fn() {
	match Insert::Fn::Fn(
		"const instantiationService = workbench.startup();\n",
		"workbench.startup();",
		"ExposeAccessor(instantiationService);",
		"/* __LAND_EXPOSE_ACCESSOR__ */",
	) {
		Insert::Outcome::InsertOutcomeEnum::Inserted(Each) => {
			assert!(
				Each.find("workbench.startup();")
					.expect("the anchor is present")
					< Each
						.find("ExposeAccessor(instantiationService);")
						.expect("the payload is present"),
				"the payload follows the anchor"
			);

			assert!(
				Each.contains("/* __LAND_EXPOSE_ACCESSOR__ payload:"),
				"the marker names the operation and its payload: {}",
				Each
			);

			// The marker carries the payload's fingerprint, so a different
			// payload is `Stale` rather than silently already present.
			assert!(
				Each.lines().any(|Line| Line.contains("payload:")),
				"the marker is stamped: {}",
				Each
			);
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
}

use LibraryRest::Insert;
