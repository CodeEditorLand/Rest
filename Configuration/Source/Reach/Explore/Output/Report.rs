//! # Reach::Explore::Output::Report: report the generative exploration

use std::path::Path;

use anyhow::Result;
use bbtree::unsync::BBTreeMap;

use crate::Layout;

use super::Producer::Const as Producer;
use crate::Reach::Explore::Classify::Context_Of::Fn as Context_Of;
use crate::Reach::Explore::Classify::Topics::Const as Topics;
use crate::Reach::Explore::Measure::Source_Sccs::Fn as Source_Sccs;
use crate::Reach::Explore::Measure::Stepwise::Fn as Stepwise;
use crate::Reach::Explore::Measure::Top::Fn as Top;
use crate::Reach::Explore::Topology::Build::Fn as Build;
use crate::Reach::Explore::Topology::Count_Seen::Fn as Count_Seen;
use crate::Reach::Explore::Topology::Reach::Fn as Reach;

/// Report the generative exploration of the pinned source tree.
pub(in crate::Reach::Explore) fn Fn(
	Paths:&Layout::Struct,

	Entries:&[&str],
) -> Result<(String, Vec<String>)> {
	let Base = Path::new(Paths.Dependency).join("src/vs");

	let Graph = Build(&Base)?;

	let Count = Graph.Files.len();

	let mut Contexts:BBTreeMap<&str, usize> = BBTreeMap::new();

	for Rel in &Graph.Files {
		*Contexts.entry(Context_Of(Rel)).or_default() += 1;
	}

	let Seeds:Vec<usize> = Entries
		.iter()
		.filter_map(|Each| {
			let Rel = Each.strip_prefix("vs/").unwrap_or(Each);

			let Rel = match Rel.strip_suffix(".js") {
				Some(Rest) => format!("{Rest}.ts"),

				None => Rel.to_string(),
			};

			Graph.Index.get(&Rel).copied()
		})
		.collect();

	let Entry_Seen = Reach(&Graph.Edges, &Seeds);

	let Entry_Count = Count_Seen(&Entry_Seen);

	let mut Out:Vec<String> = Vec::new();

	Out.push(format!(
		"explore	files={Count}	closed={}	open_inside={}	open_node={}	\
		 open_pkg={}",
		Graph.Closed,
		Graph.Open_Inside.values().sum::<usize>(),
		Graph.Open_Node.values().sum::<usize>(),
		Graph.Open_Pkg.values().sum::<usize>()
	));

	let mut Node_Dirs:BBTreeMap<String, usize> = BBTreeMap::new();

	for Rel in &Graph.Files {
		let Parts:Vec<&str> = Rel.split('/').collect();

		match Parts.iter().position(|Each| *Each == "node") {
			Some(At) => {
				*Node_Dirs.entry(Parts[..=At].join("/")).or_default() += 1;
			},

			None => {},
		}
	}

	Out.push(format!(
		"contexts	{}",
		Contexts
			.iter()
			.map(|(Each, At)| format!("{Each}={At}"))
			.collect::<Vec<_>>()
			.join(" ")
	));

	Out.push(format!("node_dirs	{}", Top(&Node_Dirs, 15)));

	Out.push(format!("hole_node	{}", Top(&Graph.Open_Node, 12)));

	let mut Context_Node:BBTreeMap<String, usize> = BBTreeMap::new();

	for (Each, Rel) in Graph.Files.iter().enumerate() {
		if Graph.Holes[Each][1] > 0 {
			*Context_Node
				.entry(Context_Of(Rel).to_string())
				.or_default() += Graph.Holes[Each][1];
		}
	}

	Out.push(format!("hole_node_by_context	{}", Top(&Context_Node, 10)));

	Out.push(format!("hole_pkg	{}", Top(&Graph.Open_Pkg, 12)));

	Out.push(format!("hole_inside	{}", Top(&Graph.Open_Inside, 8)));

	Out.push(format!(
		"entry reach	{Entry_Count}/{Count} ({:.1}%)",
		100.0 * Entry_Count as f64 / Count as f64
	));

	let mut Topic_Reach:Vec<(&str, Vec<bool>)> = Vec::new();

	for (Topic, Seed) in Topics {
		let Seen = match Graph.Index.get(*Seed).copied() {
			Some(Each) => Reach(&Graph.Edges, &[Each]),

			None => vec![false; Count],
		};

		let Reached = Count_Seen(&Seen);

		Out.push(format!(
			"topic	{Topic}	{Reached}/{Count}	({:.1}%)",
			100.0 * Reached as f64 / Count as f64
		));

		Topic_Reach.push((Topic, Seen));
	}

	// Research-assisted greedy: add the topic with the largest marginal
	// gain until no topic adds a file the entries did not already reach.
	let mut Covered = Entry_Seen.clone();

	let mut Topic_Steps = 0usize;

	let mut Remaining:Vec<(&str, Vec<bool>)> = Topic_Reach;

	while !Remaining.is_empty() {
		let mut Best = None;

		let mut Best_Gain = 0usize;

		for (At, (_, Seen)) in Remaining.iter().enumerate() {
			let Gain = (0..Count)
				.filter(|Each| Seen[*Each] && !Covered[*Each])
				.count();

			if Gain > Best_Gain {
				Best = Some(At);

				Best_Gain = Gain;
			}
		}

		let Best = R!(Let_Some(Best, Best, {
			break;
		}));

		let (Topic, Seen) = Remaining.remove(Best);

		for Each in 0..Count {
			if Seen[Each] {
				Covered[Each] = true;
			}
		}

		Topic_Steps += 1;

		let Total = Count_Seen(&Covered);

		Out.push(format!(
			"topic_greedy	{Topic_Steps}	{Topic}	+{Best_Gain}	\
			 {Total}/{Count}	({:.1}%)",
			100.0 * Total as f64 / Count as f64
		));
	}

	let mut Unreached_Areas:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Unreached = 0usize;

	for (Each, Rel) in Graph.Files.iter().enumerate() {
		if !Covered[Each] {
			Unreached += 1;

			*Unreached_Areas
				.entry(Rel.split('/').take(2).collect::<Vec<_>>().join("/"))
				.or_default() += 1;
		}
	}

	Out.push(format!(
		"unreached	{Unreached}	{}",
		Top(&Unreached_Areas, 10)
	));

	let (Scc_Count, Sources) = Source_Sccs(&Graph.Edges);

	Out.push(format!("scc	{Scc_Count} scc(s)	{} source(s)", Sources.len()));

	let (Steps, Step_Lines) = Stepwise(&Graph, &Entry_Seen, 15);

	for Line in Step_Lines {
		Out.push(Line);
	}

	Out.push(format!(
		"steps	{Steps} generative step(s) to close every inside hole"
	));

	let Body = Out.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&Body);

	let Banner = Hosted::Provenance::Markdown::Fn(Producer);

	Ok((
		format!(
			"{Banner}\n\n# Rest - Explore\n\ndigest: `{Digest}`\n\n{Body}\n"
		),
		Out,
	))
}
