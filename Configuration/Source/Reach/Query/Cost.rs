//! # Reach::Query::Cost: what one feature costs, by functionality rather than by file

/// What one feature costs, by functionality rather than by file.
///
/// A feature is named by the modules that implement it. The modules it owns are
/// the ones reachable from the product's entries that are no longer reachable
/// once the feature's own entries are removed - computed, never listed. Nothing
/// is pruned here: the answer is a measurement, so the decision is reviewable
/// before a file disappears.
///
/// This is the replacement for pattern-based exclusion. A path pattern says
/// "this file does not ship", which is a second, hand-maintained answer to a
/// question the graph can answer; it also drifts (measured 2026-12-14: the
/// `BuiltIn` family and the placement's own list disagreed in both directions).
pub fn Fn(
	Feature: &[&str],

	Paths: &Layout::RestLayoutRow,

	Entries: &[&str],
) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (All, _) = Reachable(&Base, Entries);

	let Kept: Vec<&str> = Entries
		.iter()
		.copied()
		.filter(|Each| !Feature.contains(Each))
		.collect();

	let (Remaining, _) = Reachable(&Base, &Kept);

	let Lost: Vec<&PathBuf> = All.difference(&Remaining).collect();

	let Bytes: u64 = Lost
		.iter()
		.filter_map(|Each| std::fs::metadata(Each).ok())
		.map(|Each| Each.len())
		.sum();

	println!(
		"feature	{} entr(ies) own {} module(s), {:.1} MB",
		Feature.len(),
		Lost.len(),
		Bytes as f64 / 1_048_576.0
	);

	Ok(())
}

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::Layout;
use super::Reachable::Fn as Reachable;
