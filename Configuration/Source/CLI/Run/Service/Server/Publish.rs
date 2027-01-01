//! # CLI::Run::Service::Server::Publish: what a server build publishes
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: publishes Rest's `Tree` artefact at the layout's own
//!   `Target`, with the `Product` environment variant (empty = any), and prints
//!   the element, kind and digest.
//! - Refuses a phantom artefact: the published path is
//!   `Layout::Default::Fn::Fn().Target`, never a cwd-relative guess (mechanism:
//!   layout field).
//! - `MUST NOT` fail the build on a publication error: it prints `not
//!   published: {why}` and returns (mechanism: `Result` match).
//!
//! ## Limits
//!
//! - A missing publication record leaves consumers to refuse; this step only
//!   reports it.

/// Publish the `Tree` artefact.
pub fn Fn(Store:&str) {

	// R17: the digest is recorded only when the legacy store path is enabled
	// (`LAND_STORE_LEGACY=1`) and the store exists - nothing is created
	// otherwise.
	if !(crate::Model::Fact::Legacy::Fn()
		&& std::path::Path::new(Store).is_file())

	{
		println!(
			"published	store legacy disabled or absent ({Store}); Rest Tree \
			 digest not recorded"
		);

		return;
	}

	// The variant this build produced; empty means "any" to a consumer.
	let Variant = R!(Hosted::Environment::Read::String("Product") |> Default);

	// The address the build actually wrote to, from the layout that wrote it.
	// A repo-relative guess resolved against this process's working directory
	// (`Element/Rest`) and named a path that does not exist - which the
	// refusal caught rather than recording a phantom artefact.
	//
	// `Layout::Default::Fn::Fn().Target` is relative to the run's working
	// directory (`Element/Rest`), while `Store::Runtime::Publish` resolves
	// relative addresses against the Land root; join the working directory
	// first so the publish names `Element/Rest/Target/...` instead of
	// `../Rest/...` outside the root.
	let At = match std::env::current_dir() {
		Ok(CWD) => CWD.join(crate::Layout::Default::Fn::Fn().Target),

		Err(_) => {
			std::path::PathBuf::from(crate::Layout::Default::Fn::Fn().Target)
		},
	};

	let At = At.to_string_lossy().into_owned();

	match Store::Runtime::Publish::Fn(
		std::path::Path::new(Store),

		"Rest",

		"Tree",

		&At,

		&Variant,
	) {
		Ok(Published) => {
			println!(
				"published {} {} digest {}",

				Published.Element, Published.Kind, Published.Digest
			)
		},

		Err(Why) => eprintln!("not published: {Why}"),
	}
}
