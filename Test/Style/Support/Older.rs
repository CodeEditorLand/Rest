//! # Test::Style::Support::Older: a target set that has to lower nesting

/// A target set that has to lower nesting.
///
/// `Targets::include` forces a transform without naming browsers, which avoids
/// the crate's `browserslist` feature and states the requirement directly: this
/// output must not contain nesting.
pub fn Fn() -> Targets {
	Targets {
		browsers: None,

		exclude: Features::empty(),

		include: Features::Nesting,
	}
}

use lightningcss::targets::{Features, Targets};
use LibraryRest::Style::Compile;
