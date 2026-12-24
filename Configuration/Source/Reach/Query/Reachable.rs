//! # Reach::Query::Reachable: the modules reachable from a set of entry paths

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use rayon::prelude::*;

use crate::Reach::Specifiers::Fn as Specifiers;
use crate::Reach::Support::Resolve::Fn as Resolve;

/// The modules reachable from a set of entry paths, and how many relative
/// specifiers resolved nowhere.
pub fn Fn(Base:&Path, Roots:&[&str]) -> (BBTreeSet<PathBuf>, usize) {
	let mut Seen:BBTreeSet<PathBuf> = BBTreeSet::new();

	let mut Frontier:Vec<PathBuf> = Vec::new();

	let mut Unresolved:usize = 0;

	for Each in Roots {
		let Start = Base.join(Each);

		if Start.is_file() && Seen.insert(Start.clone()) {
			Frontier.push(Start);
		}
	}

	// The graph is walked one breadth-first level at a time: every file in a
	// level is its own read and parse, so the level runs on rayon's pool and
	// the next frontier is merged in the parent's order. The reachable set
	// and the unresolved count are identical to a sequential BFS.
	while !Frontier.is_empty() {
		let Expanded:Vec<(Vec<PathBuf>, usize)> = Frontier
			.par_iter()
			.map(|File:&PathBuf| -> (Vec<PathBuf>, usize) {
				let mut Next:Vec<PathBuf> = Vec::new();

				let mut Missing = 0usize;

				let Text = R!(Take_Ok_Or(
					std::fs::read_to_string(File),
					Each,
					_,
					return (Next, Missing)
				));

				for Specifier in Specifiers(&Text, File) {
					match Resolve(File, &Specifier) {
						Some(Resolved) => Next.push(Resolved),

						// A bare specifier is a package, not a tree module;
						// only a relative one that resolves nowhere is a graph
						// hole.
						None => {
							if Specifier.starts_with('.') {
								Missing += 1;
							}
						},
					}
				}

				(Next, Missing)
			})
			.collect();

		let mut NextFrontier:Vec<PathBuf> = Vec::new();

		for (Next, Missing) in Expanded {
			Unresolved += Missing;

			for Each in Next {
				if Seen.insert(Each.clone()) {
					NextFrontier.push(Each);
				}
			}
		}

		Frontier = NextFrontier;
	}

	(Seen, Unresolved)
}
