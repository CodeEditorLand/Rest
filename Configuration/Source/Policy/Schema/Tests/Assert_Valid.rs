//! # Policy::Schema::Tests::Assert_Valid: assert every Container row is non-empty, non-zero and validates through its Kind hook

pub(super) fn Fn<Subject: Common::Notice::ContainerRow>(
	Rows: Vec<Common::Notice::Container<Subject>>,
) {
	assert!(!Subject::Row_Is_Empty(&Rows), "{}", Subject::Name);

	assert!(Subject::Row_Count(&Rows).As_U64() > 0, "{}", Subject::Name);

	for Row in Rows {
		assert!(Subject::Validate(&Row.Body).is_ok(), "{}", Row.NoticeID);
	}
}

use Common::Notice::{ContainerRow as _, Kind as _};
