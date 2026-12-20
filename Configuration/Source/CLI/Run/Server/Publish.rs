//! # CLI::Dispatch::Server::Publish: what a server build publishes
//!
//! ## Contract
//!
//! - `Fn(Store: &str)`: publishes Rest's `Tree` artefact at the layout's own
//!   `Target`, with the `Product` environment variant (empty = any), and prints
//!   the element, kind and digest.
//! - Refuses a phantom artefact: the published path is
//!   `Layout::Default::Fn().Target`, never a cwd-relative guess (mechanism:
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
	// The variant this build produced; empty means "any" to a consumer.
	let Variant = R!(std::env::var("Product") |> Default);

	// The address the build actually wrote to, from the layout that wrote it.
	// A repo-relative guess resolved against this process's working directory
	// (`Element/Rest`) and named a path that does not exist - which the
	// refusal caught rather than recording a phantom artefact.
	let At = crate::Layout::Default::Fn().Target;

	match Store::Publish::Fn(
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
