//! # Reach: what the tree actually reaches from an entry
//!
//! ## Contract
//!
//! - `Reachable(Base: &Path, Roots: &[&str]) -> (BBTreeSet<PathBuf>, usize)`:
//!   walks compiled modules from `<Roots>` under `<Base>` through relative
//!   import/export specifiers and returns the reachable paths and the count of
//!   relative specifiers that resolved nowhere.
//! - `Fn(Paths: &Layout::Struct, Entries: &[&str]) -> Result<()>`: prints the
//!   reachable module and byte totals under `Paths.Target/Paths.Out`.
//! - `Cost(Feature: &[&str], Paths: &Layout::Struct, Entries: &[&str]) ->
//!   Result<()>`: prints the modules and MB lost when `<Feature>` entries are
//!   removed from `<Entries>`.
//! - `Specifiers(Text: &str, File: &Path) -> Vec<String>`: collects static
//!   `import`, `export ... from`, dynamic `import()` and `require`/
//!   `importAMDNodeModule` specifiers from the OXC AST.
//! - `Packages(Base: &Path, Roots: &[(&str, &str)]) -> BBTreeMap<String,
//!   BBTreeSet<String>>`: walks each `(side, entry)` root with `Reachable` and
//!   records every bare specifier's package name with the sides that reach it -
//!   the curation record for which side needs which package.
//! - `MUST` count only relative specifiers as unresolved graph holes; bare
//!   specifiers are packages, not holes (mechanism: `starts_with('.')`).
//! - `MUST NOT` estimate counts; they are measured from the files.
//!
//! ## Limits
//!
//! - Dynamic `import()` is followed only for a string-literal argument;
//!   computed specifiers are not seen.
//! - An unreadable file is treated as having no imports, and its metadata
//!   length is counted as zero.
//! - Bare specifiers are not resolved into packages or `node_modules`.
//! - `Fn` and `Cost` always return `Ok(())`; failures are not reported as
//!   errors.
//!
//! Cohesive mechanism: `Reachable`, `Cost`, `Fn`, `Specifiers`, `Resolve`,
//! `Normalise` and `Collector` share one AST specifier walk and resolver; the
//! inline `Explore` module owns the source-tree exploration report.
//!
//! Because: reachability answers how much of the compiled tree the entries
//! reach without a bundler, package manager or change to the emitted bytes.

use std::path::{Component, Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use bbtree::unsync::BBTreeMap;
use anyhow::Result;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	CallExpression,
	ExportAllDeclaration,
	ExportFromDeclaration,
	Expression,
	ImportDeclaration,
	ImportExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use rayon::prelude::*;

use crate::Layout;

pub mod Explore {
	//! # Reach::Explore: the generative exploration over the pinned source
	//!
	//! ## Contract
	//!
	//! - `Render(Paths: &Layout::Struct, Entries: &[&str]) -> Result<String>`:
	//!   builds the import graph of the pinned `Paths.Dependency/src/vs`
	//!   TypeScript tree (prod files only) and renders the report with header,
	//!   digest and body.
	//! - `Fn(Paths: &Layout::Struct, Entries: &[&str]) -> Result<()>`: prints
	//!   the report lines and writes `Model/Explore.md` through
	//!   `Projective::File::Write` when the bytes differ.
	//! - `MUST` exclude `.test.ts`, `/test/` and `test/` paths (mechanism:
	//!   suffix/contains/prefix checks in `Build`).
	//! - `MUST` classify a specifier as inside, Node builtin or package hole
	//!   and count each in `Open_Inside`/`Open_Node`/`Open_Pkg` (mechanism:
	//!   `match` in `Build`).
	//! - Refuses a missing source base: returns `Err` naming the path
	//!   (mechanism: `anyhow::bail!` in `Build`).
	//!
	//! ## Limits
	//!
	//! - Does not validate `<Entries>`: an entry that resolves to no file is
	//!   ignored (`filter_map`), not refused.
	//! - A file that fails to read is treated as empty; non-literal dynamic
	//!   imports are not followed.
	//! - A failed `Projective::File::Write` prints to stderr and `Fn` still
	//!   returns `Ok(())`.
	//! - The classification lists (builtins, contexts, topics) are fixed in the
	//!   macro invocations; they are not loaded from the store.
	//!
	//! Cohesive mechanism: `Render`, `Fn`, the macro-generated classifiers and
	//! the graph/report helpers share one graph build and one report; splitting
	//! would break the single exploration pass.
	//!
	//! Because: deriving the source-tree exploration from the same OXC walk
	//! keeps the answer measured rather than estimated.

	use std::{collections::VecDeque, path::Path};

	use bbtree::unsync::BBTreeMap;
	use anyhow::Result;

	use crate::Layout;

	/// The provenance producer stamped on the exploration projection.
	const Producer:&str = "Rest explore from the pinned source";

	/// Define `Is_Builtin` from the Node builtin list.
	macro_rules! builtin_match {
		($($Name:literal),* $(,)?) => {
			/// True when the module name is a Node builtin.
			pub fn Is_Builtin(Name:&str) -> bool {
				match Name {
					$($Name => true,)*
					_ => false,
				}
			}
		};
	}

	builtin_match!(
		"assert",
		"async_hooks",
		"buffer",
		"child_process",
		"cluster",
		"console",
		"constants",
		"crypto",
		"dgram",
		"dns",
		"domain",
		"events",
		"fs",
		"http",
		"https",
		"inspector",
		"module",
		"net",
		"os",
		"path",
		"perf_hooks",
		"process",
		"punycode",
		"querystring",
		"readline",
		"repl",
		"stream",
		"string_decoder",
		"timers",
		"tls",
		"tty",
		"url",
		"util",
		"v8",
		"vm",
		"wasi",
		"worker_threads",
		"zlib",
	);

	/// Define `Context_Of` from the context list.
	macro_rules! context_match {
		($($Name:literal),* $(,)?) => {
			/// The context a source file belongs to, by its first matching path
			/// segment; `browser/common` when none matches.
			pub fn Context_Of(Rel:&str) -> &'static str {
				for Seg in Rel.split('/') {
					match Seg {
						$($Name => return $Name,)*
						_ => {},
					}
				}

				"browser/common"
			}
		};
	}

	context_match!(
		"node",
		"electron-main",
		"electron-utility",
		"electron-browser",
		"worker"
	);

	/// Define `Topics` and `Topic_Seed` from the topic list.
	macro_rules! topic_match {
		($($Topic:literal => $Seed:literal),* $(,)?) => {
			/// The process topics from the research notes and their seed module.
			pub const Topics:&[(&str, &str)] = &[$(($Topic, $Seed),)*];

			/// The seed module of one topic, by name.
			pub fn Topic_Seed(Name:&str) -> Option<&'static str> {
				match Name {
					$($Topic => Some($Seed),)*
					_ => None,
				}
			}
		};
	}

	topic_match!(
		"electron main" => "code/electron-main/main.ts",

		"shared process" => "code/electron-utility/sharedProcess/sharedProcessMain.ts",

		"CLI process" => "code/node/cliProcessMain.ts",

		"server (web/remote)" => "server/node/server.main.ts",

		"extension host" => "workbench/api/node/extensionHostProcess.ts",

		"pty host" => "platform/terminal/node/ptyHostMain.ts",

		"file watcher" => "platform/files/node/watcher/watcherMain.ts",

		"agent host" => "platform/agentHost/node/agentHostMain.ts",

		"web workbench" => "workbench/browser/web.main.ts",

		"desktop workbench" => "workbench/workbench.desktop.main.ts",

		"sessions" => "sessions/sessions.core.main.ts",
	);

	/// One import graph over the pinned source.
	struct Graph {
		Files:Vec<String>,

		Index:BBTreeMap<String, usize>,

		Edges:Vec<Vec<usize>>,

		Holes:Vec<[usize; 3]>,

		Closed:usize,

		Open_Inside:BBTreeMap<String, usize>,

		Open_Node:BBTreeMap<String, usize>,

		Open_Pkg:BBTreeMap<String, usize>,
	}

	/// Collapse `..` and `.` in a slash path without touching the filesystem.
	fn Normalise(Path:&str) -> String {
		let mut Out:Vec<&str> = Vec::new();

		for Seg in Path.split('/') {
			match Seg {
				"" | "." => {},

				".." => {
					Out.pop();
				},

				Other => Out.push(Other),
			}
		}

		Out.join("/")
	}

	/// Resolve a TypeScript specifier against the graph index.
	fn Resolve_Ts(
		From:&str,

		Spec:&str,

		Index:&BBTreeMap<String, usize>,
	) -> Option<usize> {
		let Cand = match Spec.strip_prefix("vs/") {
			Some(Rest) => Normalise(Rest),

			None => {
				match Spec.starts_with('.') {
					true => {
						let Dir = From
							.rsplit_once('/')
							.map(|(Each, _)| Each)
							.unwrap_or("");

						Normalise(&format!("{Dir}/{Spec}"))
					},

					false => return None,
				}
			},
		};

		let Cand = Cand.strip_suffix(".js").unwrap_or(&Cand).to_string();

		for Option_ in [format!("{Cand}.ts"), format!("{Cand}/index.ts"), Cand]
		{
			match Index.get(&Option_) {
				Some(&Each) => return Some(Each),

				None => {},
			}
		}

		None
	}

	/// Build the import graph under `Base`, excluding test files.
	fn Build(Base:&Path) -> Result<Graph> {
		if !Base.is_dir() {
			anyhow::bail!("explore: source base absent: {}", Base.display());
		}

		let mut Files:Vec<String> = Vec::new();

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

			let Rel = Path
				.strip_prefix(Base)
				.unwrap_or(Path)
				.to_string_lossy()
				.replace('\\', "/");

			if Rel.ends_with(".test.ts")
				|| Rel.contains("/test/")
				|| Rel.starts_with("test/")
			{
				continue;
			}

			Files.push(Rel);
		}

		Files.sort();

		let Index:BBTreeMap<String, usize> = Files
			.iter()
			.enumerate()
			.map(|(Each, Rel)| (Rel.clone(), Each))
			.collect();

		let Count = Files.len();

		let mut Edges:Vec<Vec<usize>> = vec![Vec::new(); Count];

		let mut Holes:Vec<[usize; 3]> = vec![[0; 3]; Count];

		let mut Closed = 0usize;

		let mut Open_Inside:BBTreeMap<String, usize> = BBTreeMap::new();

		let mut Open_Node:BBTreeMap<String, usize> = BBTreeMap::new();

		let mut Open_Pkg:BBTreeMap<String, usize> = BBTreeMap::new();

		for (Each, Rel) in Files.iter().enumerate() {
			let Path = Base.join(Rel);

			let Text = R!(std::fs::read_to_string(&Path) |> Default);

			for Spec in super::Specifiers(&Text, &Path) {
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
							let Bare =
								Spec.strip_prefix("node:").unwrap_or(&Spec);

							if Is_Builtin(Bare.split('/').next().unwrap_or(""))
							{
								Holes[Each][1] += 1;

								*Open_Node
									.entry(Bare.to_string())
									.or_default() += 1;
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

	/// Mark every node reachable from `Seeds` in `Edges`.
	fn Reach(Edges:&[Vec<usize>], Seeds:&[usize]) -> Vec<bool> {
		let mut Seen = vec![false; Edges.len()];

		let mut Queue = VecDeque::new();

		for &Seed in Seeds {
			if !Seen[Seed] {
				Seen[Seed] = true;

				Queue.push_back(Seed);
			}
		}

		while let Some(Each) = Queue.pop_front() {
			for &To in &Edges[Each] {
				if !Seen[To] {
					Seen[To] = true;

					Queue.push_back(To);
				}
			}
		}

		Seen
	}

	/// Count the true entries in a reachability vector.
	fn Count_Seen(Seen:&[bool]) -> usize {
		Seen.iter().filter(|Each| **Each).count()
	}

	/// The top entries of a count map, as `key=value` joined by spaces.
	fn Top(Map:&BBTreeMap<String, usize>, Limit:usize) -> String {
		let mut Item:Vec<(&String, &usize)> = Map.iter().collect();

		Item.sort_by(|A, B| B.1.cmp(A.1).then(A.0.cmp(B.0)));

		Item.into_iter()
			.take(Limit)
			.map(|(Key, Value)| format!("{Key}={Value}"))
			.collect::<Vec<_>>()
			.join(" ")
	}

	/// Kosaraju's SCCs, iterative; returns the SCC count and the source SCCs
	/// (components with no incoming edge from another component).
	fn Source_Sccs(Edges:&[Vec<usize>]) -> (usize, Vec<Vec<usize>>) {
		let Count = Edges.len();

		let mut Reverse:Vec<Vec<usize>> = vec![Vec::new(); Count];

		for (From, To) in Edges.iter().enumerate() {
			for &Each in To {
				Reverse[Each].push(From);
			}
		}

		let mut Seen = vec![false; Count];

		let mut Order:Vec<usize> = Vec::with_capacity(Count);

		for Start in 0..Count {
			if Seen[Start] {
				continue;
			}

			Seen[Start] = true;

			let mut Stack:Vec<(usize, usize)> = vec![(Start, 0)];

			while let Some((Each, At)) = Stack.last_mut() {
				let Each = *Each;

				if *At < Edges[Each].len() {
					let Next = Edges[Each][*At];

					*At += 1;

					if !Seen[Next] {
						Seen[Next] = true;

						Stack.push((Next, 0));
					}
				} else {
					Stack.pop();

					Order.push(Each);
				}
			}
		}

		let mut Component = vec![usize::MAX; Count];

		let mut Components:Vec<Vec<usize>> = Vec::new();

		for &Start in Order.iter().rev() {
			if Component[Start] != usize::MAX {
				continue;
			}

			let Id = Components.len();

			let mut Members:Vec<usize> = Vec::new();

			let mut Stack:Vec<usize> = vec![Start];

			Component[Start] = Id;

			while let Some(Each) = Stack.pop() {
				Members.push(Each);

				for &From in &Reverse[Each] {
					if Component[From] == usize::MAX {
						Component[From] = Id;

						Stack.push(From);
					}
				}
			}

			Components.push(Members);
		}

		let mut Incoming = vec![0usize; Components.len()];

		for (From, To) in Edges.iter().enumerate() {
			for &Each in To {
				if Component[From] != Component[Each] {
					Incoming[Component[Each]] += 1;
				}
			}
		}

		let Scc_Count = Components.len();

		let mut Sources:Vec<Vec<usize>> = Components
			.into_iter()
			.enumerate()
			.filter(|(Id, _)| Incoming[*Id] == 0)
			.map(|(_, Members)| Members)
			.collect();

		for Members in &mut Sources {
			Members.sort_unstable();
		}

		Sources.sort_by_key(|Members| {
			Members.first().copied().unwrap_or(usize::MAX)
		});

		(Scc_Count, Sources)
	}

	/// One greedy stepwise typed-hole exploration from the initial covered set.
	fn Stepwise(
		Graph:&Graph,

		Initial:&[bool],

		Limit:usize,
	) -> (usize, Vec<String>) {
		let Count = Graph.Files.len();

		let mut Covered = Initial.to_vec();

		let mut Lines:Vec<String> = Vec::new();

		let mut Steps = 0usize;

		let mut Cache:BBTreeMap<usize, Vec<bool>> = BBTreeMap::new();

		loop {
			let Remaining:Vec<usize> =
				(0..Count).filter(|Each| !Covered[*Each]).collect();

			if Remaining.is_empty() {
				break;
			}

			let mut Best = None;

			let mut Best_Gain = 0usize;

			for Each in Remaining {
				let Seen = Cache
					.entry(Each)
					.or_insert_with(|| Reach(&Graph.Edges, &[Each]));

				let Gain =
					(0..Count).filter(|At| Seen[*At] && !Covered[*At]).count();

				if Gain > Best_Gain {
					Best = Some(Each);

					Best_Gain = Gain;
				}
			}

			let Best = R!(Let_Some(Best, Best, {
				break;
			}));

			let Seen = Cache
				.remove(&Best)
				.unwrap_or_else(|| Reach(&Graph.Edges, &[Best]));

			let mut Closed = 0usize;

			for Each in 0..Count {
				if Seen[Each] && !Covered[Each] {
					Covered[Each] = true;

					Closed += 1;
				}
			}

			Steps += 1;

			if Lines.len() < Limit {
				let Total = Count_Seen(&Covered);

				let Inside:usize = (0..Count)
					.filter(|Each| Covered[*Each])
					.map(|Each| Graph.Holes[Each][0])
					.sum();

				let Node:usize = (0..Count)
					.filter(|Each| Covered[*Each])
					.map(|Each| Graph.Holes[Each][1])
					.sum();

				let Pkg:usize = (0..Count)
					.filter(|Each| Covered[*Each])
					.map(|Each| Graph.Holes[Each][2])
					.sum();

				Lines.push(format!(
					"step	{Steps}	seed={}	closed={Closed}	total={Total}	remaining={}	open_inside={Inside}	open_node={Node}	open_pkg={Pkg}	pct={:.1}",

					Graph.Files[Best],

					Count - Total,

					100.0 * Total as f64 / Count as f64
				));
			}
		}

		(Steps, Lines)
	}

	/// Report the generative exploration of the pinned source tree.
	fn Report(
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

		let Digest = Projective::File::Digest_Of(&Body);

		let Banner = Hosted::Provenance::Markdown(Producer);

		Ok((
			format!(
				"{Banner}\n\n# Rest - Explore\n\ndigest: `{Digest}`\n\n{Body}\n"
			),
			Out,
		))
	}

	/// Render the exploration report text (header, digest and body) without
	/// writing or printing: the gate compares the committed `Explore.md` with
	/// it.
	///
	/// # Errors
	///
	/// Returns the error from `Build` when the source base is missing.
	pub fn Render(Paths:&Layout::Struct, Entries:&[&str]) -> Result<String> {
		Ok(Report(Paths, Entries)?.0)
	}

	/// Report the generative exploration: print the lines and write the
	/// `Model/Explore.md` projection through `Projective::File::Write` when the
	/// bytes differ.
	///
	/// # Errors
	///
	/// Returns the error from `Report` when the source base is missing.
	pub fn Fn(Paths:&Layout::Struct, Entries:&[&str]) -> Result<()> {
		let (Text, Out) = Report(Paths, Entries)?;

		let ElementDir = Path::new(env!("CARGO_MANIFEST_DIR"));

		match Projective::File::Write(ElementDir, "Explore.md", &Text) {
			Ok(_) => {},

			Err(Why) => eprintln!("explore: model not written: {Why}"),
		}

		for Line in &Out {
			println!("{Line}");
		}

		Ok(())
	}
}

/// The modules reachable from a set of entry paths, and how many relative
/// specifiers resolved nowhere.
pub fn Reachable(Base:&Path, Roots:&[&str]) -> (BBTreeSet<PathBuf>, usize) {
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

/// The packages the compiled tree reaches from each side's entry.
///
/// `Roots` is `(side, entry)` pairs relative to `Base`: each side's reachable
/// module set is walked with `Reachable`, and every bare specifier in a reached
/// module is recorded under its package name with the sides that reach it.
/// Node builtins and `electron` are not packages and are skipped.
pub fn Packages(
	Base:&Path,

	Roots:&[(&str, &str)],
) -> BBTreeMap<String, BBTreeSet<String>> {
	let mut Map:BBTreeMap<String, BBTreeSet<String>> = Default::default();

	for (Side, Entry) in Roots {
		let (Files, _) = Reachable(Base, &[Entry]);

		for File in Files {
			let Text = match std::fs::read_to_string(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			for Specifier in Specifiers(&Text, &File) {
				if Specifier.starts_with('.') || Specifier.starts_with('/') {
					continue;
				}

				let Parts:Vec<&str> = Specifier.split('/').collect();

				let Name = match Parts.first() {
					Some(Each) if Each.starts_with('@') => {
						match Parts.get(1) {
							Some(Second) => format!("{Each}/{Second}"),

							None => continue,
						}
					},

					Some(Each) if !Each.is_empty() => Each.to_string(),

					_ => continue,
				};

				if crate::Reach::Explore::Is_Builtin(
					Name.strip_prefix("node:").unwrap_or(&Name),
				) || Name == "electron"
				{
					continue;
				}

				match Map.get_mut(&Name) {
					Some(Sides) => {
						Sides.insert(Side.to_string());
					},

					None => {
						let mut Sides = BBTreeSet::new();

						Sides.insert(Side.to_string());

						let _ = Map.insert(Name, Sides);
					},
				}
			}
		}
	}

	Map
}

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
pub fn Cost(
	Feature:&[&str],

	Paths:&Layout::Struct,

	Entries:&[&str],
) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (All, _) = Reachable(&Base, Entries);

	let Kept:Vec<&str> = Entries
		.iter()
		.copied()
		.filter(|Each| !Feature.contains(Each))
		.collect();

	let (Remaining, _) = Reachable(&Base, &Kept);

	let Lost:Vec<&PathBuf> = All.difference(&Remaining).collect();

	let Bytes:u64 = Lost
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

/// Report how much of the tree the entries reach.
pub fn Fn(Paths:&Layout::Struct, Entries:&[&str]) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Out);

	let (Seen, Unresolved) = Reachable(&Base, Entries);

	let mut Total:usize = 0;

	let mut TotalBytes:u64 = 0;

	let mut ReachedBytes:u64 = 0;

	let mut Reached:usize = 0;

	let Files:Vec<PathBuf> = walkdir::WalkDir::new(&Base)
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(|Entry| {
			Entry.file_type().is_file()
				&& crate::Classify::Extension::Fn(Entry.path()) == Some("js")
		})
		.map(|Entry| Entry.path().to_path_buf())
		.collect();

	// One metadata stat per file, so the count runs on the pool and the
	// totals are folded in file order.
	let Counted:Vec<(bool, u64)> = Files
		.par_iter()
		.map(|Path:&PathBuf| -> (bool, u64) {
			let Bytes =
				std::fs::metadata(Path).map(|Each| Each.len()).unwrap_or(0);

			(Seen.contains(Path), Bytes)
		})
		.collect();

	for (ReachedOne, Bytes) in Counted {
		Total += 1;

		TotalBytes += Bytes;

		if ReachedOne {
			Reached += 1;

			ReachedBytes += Bytes;
		}
	}

	println!(
		"reach\t{}/{} modules, {:.1}/{:.1} MB reachable, {} relative \
		 specifier(s) unresolved",
		Reached,
		Total,
		ReachedBytes as f64 / 1_048_576.0,
		TotalBytes as f64 / 1_048_576.0,
		Unresolved
	);

	Ok(())
}

/// Every module specifier in one file, collected by walking the OXC AST.
///
/// A visitor rather than a top-level statement scan: dynamic `import()` is an
/// expression and can sit anywhere (inside a function, a conditional, an
/// object literal), so only a real walk sees all of them. Reading the source
/// text for `import(` would also match the same characters inside a string or
/// a comment. Also records the first string argument of `require` and
/// `importAMDNodeModule` calls, which name packages placed beside the tree.
pub(crate) fn Specifiers(Text:&str, File:&Path) -> Vec<String> {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(&File.to_string_lossy()),
	)
	.parse();

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector.Out
}

/// Collects import specifiers from anywhere in a module.
struct Collector {
	Out:Vec<String>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It:&ExportAllDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_export_from_declaration(&mut self, It:&ExportFromDeclaration<'a>) {
		match It.source.value.as_str() {
			Some(Each) => {
				self.Out.push(Each.to_string());
			},

			None => {},
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match match &It.callee {
			Expression::Identifier(Each) => Some(Each.name.as_str()),

			_ => None,
		} {
			// VS Code's AMD loader and CommonJS `require` name a package in
			// their first string argument; a package reached only through
			// either still has to be placed beside the tree.
			Some("importAMDNodeModule") | Some("require") => {
				match It.arguments.first() {
					Some(Argument::StringLiteral(One)) => {
						match One.value.as_str() {
							Some(Each) => {
								self.Out.push(Each.to_string());
							},

							None => {},
						}
					},

					_ => {},
				}
			},

			_ => {},
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_import_expression(&mut self, It:&ImportExpression<'a>) {
		match &It.source {
			Expression::StringLiteral(Each) => {
				match Each.value.as_str() {
					Some(Each) => {
						self.Out.push(Each.to_string());
					},

					None => {},
				}
			},

			_ => {},
		}

		walk::walk_import_expression(self, It);
	}
}

/// Resolve a relative specifier against the importing file.
fn Resolve(From:&Path, Specifier:&str) -> Option<PathBuf> {
	if !Specifier.starts_with('.') {
		return None;
	}

	let Joined = From.parent()?.join(Specifier);

	let Normalised = Normalise(&Joined)?;

	match Normalised.extension().is_some() {
		true => Normalised.is_file().then_some(Normalised),

		false => {
			let WithJs = Normalised.with_extension("js");

			match WithJs.is_file() {
				true => Some(WithJs),

				false => {
					let Index = Normalised.join("index.js");

					Index.is_file().then_some(Index)
				},
			}
		},
	}
}

/// Collapse `..` and `.` without touching the filesystem.
fn Normalise(Path:&Path) -> Option<PathBuf> {
	let mut Out:Vec<Component> = Vec::new();

	for Each in Path.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				match Out.last() {
					Some(Component::Normal(_)) => {
						Out.pop();
					},

					_ => Out.push(Each),
				}
			},

			_ => Out.push(Each),
		}
	}

	let mut Result = PathBuf::new();

	for Each in Out {
		Result.push(Each.as_os_str());
	}

	Some(Result)
}
