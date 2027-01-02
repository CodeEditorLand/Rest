//! # Test::Disable::RetainedMatchesModuleSuffixWithSegmentBoundary: `Disable::Retained::Fn` withholds the retained issue contribution modules and never withholds a module sharing a suffix tail without a segment boundary

/// `Disable::Retained::Fn` withholds the retained issue contribution modules
/// whether the selection carries a leading slash or not, and never withholds a
/// module that only shares the tail of a retained suffix without a segment
/// boundary.
#[test]
pub fn Fn() {
	let Witness = LibraryRest::Disable::Witness::Fn();

	let Issue = Witness
		.iter()
		.find(|Each| {
			Each.Module
				== "workbench/contrib/issue/browser/issue.contribution.js"
		})
		.expect("issue browser witness");

	assert!(
		LibraryRest::Disable::Retained::Fn(Issue),
		"the leading-slash policy suffix must withhold the un-slashed witness module"
	);

	let Slashed = LibraryRest::Disable::Selection::DisableSelectionRow {
		Subject: Issue.Subject.clone(),

		Module: format!("/{}", Issue.Module),
	};

	assert!(
		LibraryRest::Disable::Retained::Fn(&Slashed),
		"a selection carrying a leading slash must be withheld too"
	);

	let Tail = LibraryRest::Disable::Selection::DisableSelectionRow {
		Subject: Issue.Subject.clone(),

		Module: String::from(
			"xworkbench/contrib/issue/browser/issue.contribution.js",
		),
	};

	assert!(
		!LibraryRest::Disable::Retained::Fn(&Tail),
		"a module sharing only the tail without a segment boundary must not be retained"
	);
}
