//! # Prerequisite::ExtensionPoint::Read::JSON: render the names as JSON
//!
//! ## Contract
//!
//! - `Fn(Names: &BBTreeSet<String>, Eol: &str) -> String`: renders the names as
//!   the JSON array upstream commits, using `<Eol>`.
//!
//! ## Limits
//!
//! - Names are emitted in sorted set order, one per line.

/// The names as the JSON array upstream commits.
pub fn Fn(Names: &bbtree::unsync::BBTreeSet<String>, Eol: &str) -> String {
	let Body = Names
		.iter()
		.map(|Each| format!("\t\"{}\"", Each))
		.collect::<Vec<String>>()
		.join(&format!(",{Eol}"));

	format!("[{Eol}{Body}{Eol}]{Eol}")
}
