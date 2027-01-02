//! # Fact::Upstream::Contribution::Projection::Test::Render::Parallel_Render_Both_Matches_Sequential_Renders: `Render::Both` matches sequential Rust and TypeScript renders, including under concurrency

#[test]
pub fn Fn() {
	let Model = Derive::Fn(
		&Sample::Fn(),
		&Sample_Commands::Fn(),
		&Sample_Menus::Fn(),
		&Sample_Keybindings::Fn(),
		&[],
	)
	.expect("derive projection");

	let Sequential = (Render::Rust::Fn(&Model), Render::TypeScript::Fn(&Model));

	assert_eq!(Render::Both::Fn(&Model), Sequential);

	let Concurrent: Vec<(String, String)> = std::thread::scope(|Scope| {
		let Handles: Vec<_> =
			(0..4).map(|_| Scope.spawn(|| Render::Both::Fn(&Model))).collect();

		Handles
			.into_iter()
			.map(|Handle| Handle.join().expect("render worker"))
			.collect()
	});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential,
			"parallel render bytes equal the sequential renders"
		);
	}
}

use super::super::{
	super::{Derive, Render},
	Support::{Sample, Sample_Commands, Sample_Keybindings, Sample_Menus},
};
