//! # Fact::Scan::File::Is_Test: whether a path names a test fixture
//!
//! ## Contract
//!
//! - `Fn(<Relative>) -> bool`: true when the relative path has a `test`,
//!   `tests` or `__tests__` segment, or its file name ends with `.test.ts`,
//!   `.test.tsx` or `.test.mts`.
//!
//! ## Limits
//!
//! - A test helper outside a test directory without a `.test.` name is not
//!   recognised.

/// Whether a relative path names a test fixture rather than product source.
pub(super) fn Fn(Relative:&str) -> bool {

	let Segments:Vec<&str> = Relative.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))

	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")

		|| Name.ends_with(".test.tsx")

		|| Name.ends_with(".test.mts")
}
