//! # Test::LifecyclePhase::UpstreamLifecyclePhaseIsReflected: reflect VS Code's `LifecyclePhase` and assert its members and values

/// Reflect VS Code's `LifecyclePhase` and assert its members and values.
#[test]
pub fn Fn() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src/vs")
		.join("workbench/services/lifecycle/common/lifecycle.ts");

	let Rows = LifecyclePhase::Fn(&Path)
		.expect("the VS Code lifecycle phase enum is reflected");

	let Expected =
		[("Starting", 1u32), ("Ready", 2), ("Restored", 3), ("Eventually", 4)];

	assert_eq!(
		Rows.len(),
		Expected.len(),
		"the whole enum is reflected: {Rows:?}"
	);

	for (Row, (Name, Value)) in Rows.iter().zip(Expected) {
		assert_eq!(Row.Name, Name, "declaration order matches upstream");

		assert_eq!(Row.Value, Value, "{Name} keeps its upstream value");

		assert_eq!(
			Row.Origin,
			format!(
				"vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.{Name}"
			),
			"{Name} carries its upstream symbol identity: {}",
			Row.Origin
		);
	}
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::LifecyclePhase;
