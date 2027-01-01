//! # CLI::Run::Inspect::Model: the `Model` verb
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: re-emits the Element's `Model/*.md`
//!   projections from the store at `Store::Path()` with `LAND_REVISION` (or
//!   `working-tree`) and prints each projected path - no tree rebuild.
//! - Refuses an emit error by returning it (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It writes projections only; it does not refresh the store's facts.

/// Run `model`: re-emit the Element's projections from the store.
pub fn Fn() -> anyhow::Result<()> {

	let Store = super::super::Service::Store::Path();

	let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Revision = Hosted::Environment::Read::String("LAND_REVISION")
		.unwrap_or_else(|| String::from("working-tree"));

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
