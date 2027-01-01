//! # CLI::Run::Service::Server::Model: the projection a server build refreshes
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: re-emits Rest's `Model/*.md` projections through
//!   `Model::Emit` with `CARGO_MANIFEST_DIR` and `LAND_REVISION` (default
//!   `working-tree`), printing each projected path.
//! - `MUST NOT` fail the build on a projection error: the failure is printed as
//!   `not projected: {why}` and the function returns (mechanism: `Result`
//!   match).
//!
//! ## Limits
//!
//! - It does not create the store or verify that the projections are fresh.

/// Re-emit the Element's projections from the store (or from the generated
/// `Generated/Fact` tree when `Knowledge.redb` is absent, R17).
pub fn Fn(Store:&str) {

	// R17: `Model::Emit` skips its Requirement/Receipt store rows when the
	// store file is absent and reads the projections from the generated fact
	// tree, so the projections are still re-emitted without creating a store.
	let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Revision = Hosted::Environment::Read::String("LAND_REVISION")
		.unwrap_or_else(|| String::from("working-tree"));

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
