//! # CLI::Dispatch::Server::Publish: what a server build publishes
//!
//! ## What this is
//!
//! After a successful compile: the `Tree` artefact (the address the build
//! actually wrote to) and the `Notice` derivation, projected as a file a
//! reader can diff and a consumer can verify.
//!
//! ## Why it exists
//!
//! The next Element's `Poll` reads these records; a tree on disk without a
//! published digest leaves it refusing. Publishing is its own step so the
//! verb's order (compile -> publish -> facts -> model) is readable as three
//! calls.
//!
//! ## What it refuses
//!
//! - A publication that fails the build: the tree exists either way, and a
//!   missing record makes *consumers* refuse rather than proceed - the failure
//!   is fail-safe, which is why it is a warning and not an error.
//! - A phantom artefact: the address published is the layout's own `Target`,
//!   never a repo-relative guess resolved against the process's cwd.

/// Publish the `Tree` artefact and project the `Notice` derivation.
pub fn Fn(Store:&str) {
	// The variant this build produced; empty means "any" to a consumer.
	let Variant = R!(std::env::var("Product") |> Default);

	// The address the build actually wrote to, from the layout that wrote it.
	// A repo-relative guess resolved against this process's working directory
	// (`Element/Output`) and named a path that does not exist - which the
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

	// The derivation, written down: the same declaration the macro expanded
	// into this crate, as a file a reader can diff and a consumer can verify.
	let Text = Store::Derive::Notice("Rest", &[]);

	match Text {
		Ok(Text) => {
			let At = std::path::Path::new(crate::Layout::Default::Projection)
				.join("Notice")
				.join("Rest.rs");

			match Store::Project::Fn(
				std::path::Path::new(Store),
				&At,
				"Rest",
				"Notice",
				&Text,
			) {
				Ok(Projected) => {
					println!(
						"projected {} {} digest {}",
						Projected.Element, Projected.Kind, Projected.Digest
					)
				},

				Err(Why) => eprintln!("not projected: {Why}"),
			}
		},

		Err(Why) => eprintln!("not projected: {Why}"),
	}
}
