//! # Test::Disable::LivenessGuard: the liveness guard keeps every module the compiled tree still needs and rusts only a compiled module nothing imports or mentions

/// The liveness guard keeps every module the compiled tree still needs and
/// rusts only a compiled module nothing imports or mentions.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("land-disable-liveness", "guard");

	let Dir = Root.join("vs").join("fixture");

	std::fs::create_dir_all(&Dir).expect("fixture dir");

	std::fs::write(
		Dir.join("importer.js"),
		"import { x } from \"./target.js\";\nexport const y = x;\n",
	)
	.expect("importer");

	std::fs::write(Dir.join("target.js"), "export const x = 1;\n")
		.expect("target");

	std::fs::write(Dir.join("mentioned.js"), "export const z = 2;\n")
		.expect("mentioned");

	std::fs::write(
		Dir.join("mentioner.js"),
		"export const name = \"vs/fixture/mentioned.js\";\n",
	)
	.expect("mentioner");

	std::fs::write(Dir.join("dead.js"), "export const dead = 3;\n")
		.expect("dead");

	std::fs::write(
		Dir.join("self.js"),
		"export { self } from \"./self.js\";\n",
	)
	.expect("self");

	std::fs::write(Dir.join("entry.js"), "export const entry = 4;\n")
		.expect("entry");

	let Candidate = |Compiled: &str, Disposition: &str, Reason: &str| {
		Liveness::Candidate {
			Compiled: String::from(Compiled),

			Disposition: String::from(Disposition),

			Reason: String::from(Reason),
		}
	};

	let Rows = vec![
		Candidate("vs/fixture/target.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/mentioned.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/dead.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/self.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/missing.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/entry.js", "Candidate", "graph-unreachable"),
		Candidate("vs/fixture/kept.js", "Kept", "required-entry"),
	];

	let Existing = vec![Disable::Selection::DisableSelectionRow {
		Subject: Disable::Subject::DisableSubjectEnum::Contribution(
			String::from("existing"),
		),

		Module: String::from("vs/fixture/entry.js"),
	}];

	let Verdicts = Liveness::Guard(&Root, &Rows, &Existing);

	let Verdict = |Module: &str| {
		Verdicts
			.iter()
			.find(|Each| Each.Module == Module)
			.unwrap_or_else(|| panic!("missing verdict {Module}"))
	};

	assert_eq!(Verdicts.len(), 7);

	assert_eq!(Verdict("vs/fixture/target.js").Disposition, "kept");

	assert_eq!(
		Verdict("vs/fixture/target.js").Reason,
		"imported-by:vs/fixture/importer.js"
	);

	assert_eq!(Verdict("vs/fixture/mentioned.js").Disposition, "kept");

	assert_eq!(
		Verdict("vs/fixture/mentioned.js").Reason,
		"referenced-by:vs/fixture/mentioner.js"
	);

	assert_eq!(Verdict("vs/fixture/dead.js").Disposition, "rust");

	assert_eq!(
		Verdict("vs/fixture/dead.js").Reason,
		"graph-unreachable-no-importer"
	);

	assert_eq!(Verdict("vs/fixture/self.js").Disposition, "rust");

	assert_eq!(Verdict("vs/fixture/missing.js").Reason, "not-compiled");

	assert_eq!(Verdict("vs/fixture/entry.js").Reason, "already-selected");

	assert_eq!(Verdict("vs/fixture/kept.js").Reason, "required-entry");

	assert_eq!(
		Liveness::Guard(&Root, &Rows, &Existing),
		Verdicts,
		"the guard is deterministic"
	);

	let Sorted: Vec<String> =
		Verdicts.iter().map(|Each| Each.Module.clone()).collect();

	let mut Ordered = Sorted.clone();

	Ordered.sort();

	assert_eq!(Sorted, Ordered, "verdicts are sorted by module");

	Scratch::Clean::Fn(&Root);
}

/// The generated table compiled into Rest is structurally sound and sorted.
#[test]
pub fn Table_Is_Well_Formed() {
	assert_eq!(Liveness::Table::SCHEMA, "Land.ContributionDCE/1");

	assert_eq!(Liveness::Table::POLICY, "contribution-dce/1");

	assert_eq!(
		Liveness::Table::ROWS.len(),
		Liveness::Table::CANDIDATES + Liveness::Table::KEPT
	);

	assert_eq!(Liveness::Table::PLAN_DIGEST.len(), 64);

	assert_eq!(Liveness::Table::GRAPH_DIGEST.len(), 64);

	assert_eq!(Liveness::Table::ELIGIBLE.len(), Liveness::Table::CANDIDATES);

	let mut Previous = String::new();

	for Row in Liveness::Table::ROWS {
		assert_eq!(Row.Kind, "WorkbenchModule");

		assert_eq!(Row.Confidence, "High");

		assert!(Row.Disposition == "Candidate" || Row.Disposition == "Kept");

		assert!(!Row.Reason.is_empty());

		assert!(Row.Compiled.ends_with(".js"));

		assert!(Row.Compiled > Previous.as_str(), "rows are strictly sorted");

		Previous = Row.Compiled.to_string();
	}
}

use LibraryRest::{Disable, Disable::Liveness};
use TestSupport::Scratch;
