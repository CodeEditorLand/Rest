//! # Reach::Explore::Output::Fn: report the generative exploration

/// Report the generative exploration: print the lines and write the
/// `Model/Explore.md` projection through `Projective::File::Write::Fn` when the
/// bytes differ.
///
/// # Errors
///
/// Returns the error from `Report` when the source base is missing.
pub fn Fn(Paths:&Layout::RestLayoutRow, Entries:&[&str]) -> Result<()> {

	let (Text, Out) = Report(Paths, Entries)?;

	match Projective::File::Write::Fn(
		Path::new(env!("CARGO_MANIFEST_DIR")),

		"Explore.md",

		&Text,
	) {
		Ok(_) => {},

		Err(Why) => {
			Hosted::BestEffort_Stderr!("explore: model not written: {Why}\n")
		},
	}

	for Line in &Out {
		println!("{Line}");
	}

	Ok(())
}

use std::path::Path;

use anyhow::Result;

use crate::Layout;

use super::Report::Fn as Report;
