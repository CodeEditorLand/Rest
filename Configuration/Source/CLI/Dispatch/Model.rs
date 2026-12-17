//! # CLI::Dispatch::Model: the `model` verb
//!
//! ## What this is
//!
//! A projection refresh: reads the store and writes the Element's `Model/*.md`
//! files - no tree rebuild.
//!
//! ## Why it exists
//!
//! The human/git view of the facts is a projection under `Element/Rest/Model`,
//! digest-pinned and gated against a fresh render. Refreshing it after a facts
//! pass is one verb so a caller does not have to know the template shape.
//!
//! ## What it refuses
//!
//! - A projection write reported as a list of paths only when it succeeded: an
//!   emit error is returned to the caller.

/// Run `model`: re-emit the Element's projections from the store.
pub fn Fn() -> anyhow::Result<()> {
	let Store = std::env::var("LAND_STORE")
		.unwrap_or_else(|_| String::from("../../Target/Knowledge.redb"));

	let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Revision = std::env::var("LAND_REVISION")
		.unwrap_or_else(|_| String::from("working-tree"));

	match crate::Model::Emit(
		std::path::Path::new(&Store),
		ElementDir,
		&Revision,
	) {
		Ok(Paths) => {
			for At in Paths {
				println!("model\tprojected {}", At.display());
			}

			Ok(())
		},

		Err(Why) => Err(anyhow::anyhow!(Why)),
	}
}
