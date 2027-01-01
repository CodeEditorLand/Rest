//! # Artifact::Server::Candidate::Mirror: one placement whose destination mirrors its source

/// One placement whose destination mirrors its source: the same relative
/// path under the target tree.
///
/// Four of the six placements are exactly this, and each wrote the relative
/// path twice - once under the dependency, once under the target. The two
/// sides are not independent facts: a placement that read `product.json`
/// from one directory and wrote a differently-named file to the other is
/// the bug this shape cannot express.
///
/// `Force` is fixed at true: a placement that refuses to overwrite would
/// leave the previous build's file in a tree the compile just rewrote.
pub fn Fn(
	Paths: &Layout::RestLayoutRow,

	Relative: &str,

	Recursive: bool,

	Exclude: Vec<String>,
) -> Candidate {

	Candidate {
		Exclude,

		Force: true,

		From: Join!(Paths.Dependency, Relative),

		Recursive,

		To: Join!(Paths.Target, Relative),
	}
}

use crate::{
	Artifact::Model::Candidate::ModelCandidateRow as Candidate,
	Layout,
};
