//! # Test::Explore::TheExplorationRunsOverTheDefaultLayout: `Explore::Render` runs over the default layout and the product's entry set without refusing and without rewriting the committed projection

/// `Explore::Render` runs over the default layout and the product's entry set
/// without refusing and without rewriting the committed projection.
#[test]
pub fn Fn() {
	Explore::Output::Render::Fn(
		&LibraryRest::Layout::Default::Fn::Fn(),
		LibraryRest::Server::Gate::Product::Fn().Entries(),
	)
	.expect("the exploration runs over the pinned source");
}

use LibraryRest::Reach::Explore;
