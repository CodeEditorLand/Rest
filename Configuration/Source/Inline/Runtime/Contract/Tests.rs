//! # Inline::Runtime::Contract::Tests: the helper names and compiled sources stay aligned in order

/// The helper names and compiled sources stay aligned in order.
#[test]
fn NamesAndSourcesAgreeInOrder() {
	assert_eq!(
		super::Names::Const,
		["decorate", "decorateParam", "decorateMetadata", "usingCtx"],
		"the OXC runtime helper import names keep their declared order"
	);

	assert_eq!(
		super::Sources::Const.len(),
		super::Names::Const.len(),
		"one compiled helper source per declared helper name"
	);

	assert!(
		super::Sources::Const.iter().all(|Source| !Source.is_empty()),
		"every compiled helper source is embedded"
	);
}
