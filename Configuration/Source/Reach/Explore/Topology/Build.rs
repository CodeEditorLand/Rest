//! # Reach::Explore::Topology::Build: build the import graph under Base

/// Build the import graph under `Base`, excluding test files.
pub(in crate::Reach::Explore) fn Fn(Base: &Path) -> Result<Graph> {
	if !Base.is_dir() {
		anyhow::bail!("explore: source base absent: {}", Base.display());
	}

	let mut Files: Vec<String> = Vec::new();

	for Entry in walkdir::WalkDir::new(Base)
		.sort_by_file_name()
		.into_iter()
		.filter_map(|Each| Each.ok())
	{
		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("ts") {
			continue;
		}

		let Rel = Path.strip_prefix(Base).unwrap_or(Path).to_string_lossy();

		let Rel = Spatial::Path::Slash::Fn(&Rel);

		if Rel.ends_with(".test.ts")
			|| Rel.contains("/test/")
			|| Rel.starts_with("test/")
		{
			continue;
		}

		Files.push(Rel);
	}

	Files.sort();

	let Index: BBTreeMap<String, usize> = Files
		.iter()
		.enumerate()
		.map(|(Each, Rel)| (Rel.clone(), Each))
		.collect();

	let Count = Files.len();

	let mut Edges: Vec<Vec<usize>> = vec![Vec::new(); Count];

	let mut Holes: Vec<[usize; 3]> = vec![[0; 3]; Count];

	let mut Closed = 0usize;

	let mut Open_Inside: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Open_Node: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Open_Pkg: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Each, Rel) in Files.iter().enumerate() {
		let Path = Base.join(Rel);

		let Text = R!(Hosted::Scan::File::Text(&Path) |> Map(|Text| Text.to_string()) |> Default);

		for Spec in Specifiers(&Text, &Path) {
			match Resolve_Ts(Rel, &Spec, &Index) {
				Some(To) => {
					Edges[Each].push(To);

					Closed += 1;
				},

				None => {
					if Spec.starts_with('.') || Spec.starts_with("vs/") {
						Holes[Each][0] += 1;

						*Open_Inside.entry(Spec).or_default() += 1;
					} else {
						let Bare = Spec.strip_prefix("node:").unwrap_or(&Spec);

						if Is_Builtin(Bare.split('/').next().unwrap_or("")) {
							Holes[Each][1] += 1;

							*Open_Node.entry(Bare.to_string()).or_default() +=
								1;
						} else {
							Holes[Each][2] += 1;

							*Open_Pkg.entry(Spec).or_default() += 1;
						}
					}
				},
			}
		}
	}

	for To in &mut Edges {
		To.sort_unstable();

		To.dedup();
	}

	Ok(Graph {
		Closed,
		Edges,
		Files,
		Holes,
		Index,
		Open_Inside,
		Open_Node,
		Open_Pkg,
	})
}

use std::path::Path;

use anyhow::Result;
use bbtree::unsync::BBTreeMap;

use crate::Reach::{
	Explore::Classify::Is_Builtin::Fn as Is_Builtin,
	Specifiers::Fn as Specifiers,
};
use super::{Graph::TopologyGraphRow as Graph, Resolve_Ts::Fn as Resolve_Ts};
