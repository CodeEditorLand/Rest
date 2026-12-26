/// The rendered exploration matches the committed `Explore.md`.
#[test]
pub fn Fn() {

	let Layout = LibraryRest::Layout::Default::Fn::Fn();

	let Text = Explore::Output::Render::Fn(
		&Layout,

		LibraryRest::Server::Gate::Product::Fn().Entries(),
	)
	.expect("renders the exploration");

	Projective::File::Gate::Fn(
		std::path::Path::new(env!("CARGO_MANIFEST_DIR")),

		"Explore.md",

		&Text,
	)
	.expect("the committed projection is current");
}

use LibraryRest::Reach::Explore;
