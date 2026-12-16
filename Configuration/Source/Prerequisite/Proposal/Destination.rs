//! # Prerequisite::Proposal::Destination: where the registry is written
//!
//! ## What this is
//!
//! The file the proposal registry is written to, relative to the repository
//! root.
//!
//! ## What it refuses
//!
//! - A second destination: the path is stated once here, so the writer and the
//!   test that checks the output cannot disagree about it.

pub const Const:&str =
	"src/vs/platform/extensions/common/extensionsApiProposals.ts";
