//! # Fact::Scan::File::Is_Candidate: whether a path is one scanned product source
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> bool`: true when the root-relative path ends with `.ts`
//!   or `.tsx` and `Fact::Scan::File::Is_Test::Fn` does not name a test
//!   fixture.
//! - `MUST` be the one candidate rule the walk and the fact-family impact
//!   declaration both use; no second extension or test-fixture list exists.
//!
//! ## Limits
//!
//! - Extension matching is case-sensitive, matching `Classify::Extension`.
//! - The test-fixture rule is `Is_Test::Fn`: a `test`, `tests` or `__tests__`
//!   segment or a `.test.ts`/`.test.tsx`/`.test.mts` name.

/// Whether a root-relative path is one scanned upstream product source.
pub fn Fn(Relative: &str) -> bool {
	if !Relative.ends_with(".ts") && !Relative.ends_with(".tsx") {
		return false;
	}

	!super::Is_Test::Fn(Relative)
}
