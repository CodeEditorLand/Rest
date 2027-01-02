//! # Test::Fact::Commands::CosmeticPoisonLeavesCommandsUnchanged: cosmetic poison (an appended comment) leaves the extracted commands equal

/// Cosmetic poison (an appended comment) leaves the extracted commands equal.
#[test]
pub fn Fn() {
	let At = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/\
		 browser/actions/windowActions.ts",
	);

	let Text = std::fs::read_to_string(&At).expect("pinned module reads");

	let Extract = |Source: &str| -> Vec<(String, Option<u32>)> {
		let Allocator = oxc_allocator::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			Source,
			oxc_span::SourceType::ts(),
		);

		let mut Rows: Vec<(String, Option<u32>)> =
			LibraryRest::Fact::Declaration::Commands::From::Fn(
				Source,
				&Parsed.program,
			)
			.into_iter()
			.map(|Each| (Each.ID, Each.Line))
			.collect();

		Rows.sort();

		Rows
	};

	let Baseline = Extract(&Text);

	assert!(!Baseline.is_empty(), "the pinned module registers commands");

	let Poisons = [
		("comment", format!("{Text}\n// cosmetic poison: comment only\n")),
		("whitespace", format!("{Text}\n   \n	\n")),
	];

	for (Kind, Poisoned) in &Poisons {
		assert_eq!(
			Baseline,
			Extract(Poisoned),
			"{Kind} cosmetic poison must not change the extracted commands"
		);
	}
}
