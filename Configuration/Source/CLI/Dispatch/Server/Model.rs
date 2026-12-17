//! # CLI::Dispatch::Server::Model: the projection a server build refreshes
//!
//! ## What this is
//!
//! Re-emits Rest's own `Model/*.md` projections after the facts pass, so the
//! git view matches the tables the build just wrote.
//!
//! ## Why it exists
//!
//! A facts pass without its projection leaves the store's human view stale.
//! The projection is its own step so the verb's order is readable as three
//! calls: publish, facts, model.
//!
//! ## What it refuses
//!
//! - A projection failure that fails the build: the tree and the facts exist
//!   either way; a stale projection is reported (`not projected: ...`).

/// Re-emit the Element's projections from the store.
pub fn Fn(Store:&str) {
	let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Revision = std::env::var("LAND_REVISION")
		.unwrap_or_else(|_| String::from("working-tree"));

	match crate::Model::Emit(std::path::Path::new(Store), ElementDir, &Revision)
	{
		Ok(Paths) => {
			for At in Paths {
				println!("model\tprojected {}", At.display());
			}
		},

		Err(Why) => eprintln!("not projected: {Why}"),
	}
}
