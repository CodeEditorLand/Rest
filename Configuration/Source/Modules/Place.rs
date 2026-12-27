//! # Modules::Place: place every package in the closure of the requirements
//!
//! ## Contract
//!
//! - `Fn(<Names>, <Destination>, <Aliases>)`: place the closure of
//!   unconstrained (`*`) requirements into the `node_modules` directory
//!   `<Destination>`.
//! - `Scoped(<Requirements>, <Root>, <Aliases>)`: place the closure of
//!   range-bearing requirements under `<Root>` (the directory that contains
//!   `node_modules` and each scoped extension directory).
//! - `MUST` resolve every edge against the range declared by its requiring
//!   manifest: a package is chosen only when its installed version satisfies
//!   that range; a pnpm virtual-store sibling that does not satisfy the range
//!   is not accepted merely because it is the first one found (mechanism:
//!   `Semver::Satisfies`, `Catalog::Of` and `Choose`).
//! - `MUST` keep one hoisted copy per package name at `<Root>/node_modules` (or
//!   `<Destination>` for `Fn`) and place a compatible alternative in the
//!   requiring package's own `node_modules/<name>` whenever the hoisted copy
//!   does not satisfy the requiring manifest's range, so Node resolves the
//!   declared version from that package (mechanism: the fixed-point nesting
//!   pass over `Placements` and `Resolve_Placed`).
//! - `MUST` hoist the version that satisfies the most top-level requirements
//!   (shared unscoped requirements first, then scoped extension requirements,
//!   then all transitive demands); ties prefer the workspace-root installed
//!   version and then the higher version (mechanism: `Better` and
//!   `Version_Order`).
//! - `MUST` give a scoped requirement whose range the hoisted version does not
//!   satisfy its own copy under `<Root>/<scope>/node_modules/<name>`, so a
//!   built-in extension can carry a version conflicting with another built-in
//!   (mechanism: the scoped placement pass).
//! - `MUST` place every package that loads the extension API (`vscode`) from
//!   runtime JavaScript, and every package that transitively depends on one,
//!   inside each consuming extension's own directory
//!   (`<Root>/<scope>/node_modules/...`), even when the hoisted copy would
//!   satisfy the declared range. The extension host attributes `vscode` imports
//!   to an extension by the requiring file's path; a shared
//!   `extensions/node_modules` copy falls back to `nullExtensionDescription`,
//!   which makes every notification from e.g. `vscode-languageclient` show
//!   "Null Extension Description" (mechanism: `Requires_Vscode` and
//!   `Loads_Vscode`).
//! - `MUST` prefer an exact version pin (`0.0.2-205`) over another version with
//!   the same numeric core when the suffix differs (mechanism: `Exact`).
//! - `MUST` follow `dependencies` and `optionalDependencies`; an optional
//!   dependency that is absent or rejects the host through `os`/`cpu`/`libc` is
//!   skipped silently, while a required one that cannot be resolved is reported
//!   in `Missing` (mechanism: `HostCompatible` and the optional flag on the
//!   queue).
//! - `MUST` check `engines` and required peer dependencies and report a
//!   mismatch as a warning, and report every requirement whose declared range
//!   no installed version satisfies, while still placing the best candidate so
//!   the rest of the tree resolves (mechanism: `Warnings`).
//! - `MUST` honour an alias `(package, placed name)` for the hoisted
//!   destination name (mechanism: `Aliases` lookup). An alias target that is a
//!   pure re-export facade (its main module only re-exports its single
//!   npm-aliased dependency) is replaced by that real dependency, so the alias
//!   name receives the real distribution's files, including the TypeScript
//!   compiler `lib/` tree language servers read at runtime (mechanism:
//!   `Unwrap_Facade`).
//! - `MUST` exclude per placed package: ordinary packages drop `*.d.ts` as
//!   compile-time-only, while a TypeScript compiler distribution (`typescript`
//!   or any `@typescript/*` package) keeps its `*.d.ts` library files
//!   (mechanism: `Exclusions::Fn` with the package's manifest name).
//!
//! ## Limits
//!
//! - Does not fail the call on a missing package: it records and reports it,
//!   then returns `Ok(())`.
//! - Candidate versions come from the workspace `node_modules` roots and their
//!   pnpm `.pnpm` virtual stores; a compatible version that is not installed
//!   cannot be placed and is reported instead.
//! - Does not read a lockfile; the installed manifests are the source of
//!   versions and ranges. Prerelease suffixes are ignored by `Semver` for range
//!   matching and only used for candidate ordering and exact pins.
//! - Peer checks report required peers but do not add them to the closure;
//!   engine checks cover `engines.node` and `engines.npm` only.

/// One top-level runtime package requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
	/// The package name as the requiring extension or caller spells it.
	pub Name:String,

	/// The declared npm-style version range (`*` when unconstrained).
	pub Range:String,

	/// The extension directory under the extensions root the requirement
	/// belongs to when a conflicting version must be nested in that
	/// extension's own `node_modules`. `None` for shared requirements every
	/// extension resolves from the hoisted tree.
	pub Scope:Option<String>,
}

/// One resolved package copy to publish.
#[derive(Clone, Debug)]
pub(crate) struct Placement {
	/// Absolute directory the package is copied to.
	pub(crate) Target:PathBuf,

	/// The installed package directory the files are copied from.
	pub(crate) Directory:PathBuf,

	/// The package name the placement was resolved under.
	pub(crate) Name:String,

	/// The installed package's own manifest `name` (the real distribution,
	/// even when placed under an alias or unwrapped from a re-export facade).
	pub(crate) Package:String,

	/// The installed version declared by the package manifest, when any.
	pub(crate) Version:Option<String>,
}

/// The resolved closure: every copy to publish, the required packages that
/// could not be resolved and the warnings to report.
pub(crate) struct Resolved {
	pub(crate) Packages:Vec<Placement>,

	pub(crate) Missing:Vec<String>,

	pub(crate) Warnings:Vec<String>,

	/// Whether two packages claimed the same destination path.
	pub(crate) Ambiguous:bool,
}

/// Place every package in the closure of `Names` into `Destination`, treating
/// every name as an unconstrained (`*`) requirement. `Destination` is the
/// `node_modules` directory itself.
pub fn Fn(
	Names:&[String],

	Destination:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {
	let Requirements:Vec<Requirement> = Names
		.iter()
		.map(|Name| {
			Requirement {
				Name:Name.clone(),

				Range:String::from("*"),

				Scope:None,
			}
		})
		.collect();

	let Resolved = Plan(&Requirements, Destination, None, Aliases);

	Publish(Resolved, Destination)
}

/// Place the closure of range-bearing requirements under `Root`, the
/// directory that contains `node_modules` and each scoped extension directory
/// (`<Target>/extensions` for the built-ins). A requirement with a `Scope`
/// may get its own compatible copy under `<Root>/<scope>/node_modules` when
/// the hoisted version does not satisfy the extension's declared range.
pub fn Scoped(
	Requirements:&[Requirement],

	Root:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {
	let Destination = Root.join("node_modules");

	let Resolved = Plan(Requirements, &Destination, Some(Root), Aliases);

	Publish(Resolved, &Destination)
}

/// Resolve the closure and publish every copy. Warnings, missing packages and
/// the summary are printed here; `Destination` is the `node_modules`
/// directory shown in the summary.
fn Publish(Resolved:Resolved, Destination:&Path) -> anyhow::Result<()> {
	for Warning in &Resolved.Warnings {
		println!("modules\twarn: {Warning}");
	}

	let mut Placed = 0usize;

	let mut Failed = 0usize;

	for Each in &Resolved.Packages {
		match crate::Artifact::Operation::Fn::Fn(std::slice::from_ref(
			&crate::Artifact::Model::Candidate::Struct {
				Exclude:Exclusions(&Each.Package),

				Force:true,

				From:R!(Each.Directory |> Lossy),

				Recursive:true,

				To:R!(Each.Target |> Lossy),
			},
		)) {
			crate::Artifact::Model::Outcome::Enum::Published(_)
			| crate::Artifact::Model::Outcome::Enum::Unchanged(_) => {
				Placed += 1;
			},

			crate::Artifact::Model::Outcome::Enum::Missing
			| crate::Artifact::Model::Outcome::Enum::Conflict(_)
			| crate::Artifact::Model::Outcome::Enum::Refused(_) => {
				Failed += 1;

				println!(
					"modules\twarn: package {} did not place at {}",
					Each.Name,
					Each.Target.display()
				);
			},
		}
	}

	for Name in &Resolved.Missing {
		println!(
			"modules\twarn: dependency {Name} is not installed in the \
			 workspace node_modules"
		);
	}

	println!(
		"modules\t{} package(s) placed at {}, {} missing, {} failed",
		Placed,
		Destination.display(),
		Resolved.Missing.len(),
		Failed
	);

	Ok(())
}

/// One installed candidate for a package name.
#[derive(Clone)]
struct Candidate {
	/// The installed directory as found (a workspace-root link is followed by
	/// the copy, not by this path).
	Directory:PathBuf,

	/// The canonical package directory, the identity of one installed
	/// version.
	RealDirectory:PathBuf,

	Version:Option<String>,

	Manifest:Option<serde_json::Value>,

	/// Whether the candidate is the direct `<root>/<name>` link.
	Root:bool,
}

/// One package instance in the dependency graph.
struct Node {
	/// The name the instance was first requested under.
	Name:String,

	/// The installed package's own manifest `name`.
	Package:String,

	Directory:PathBuf,

	RealDirectory:PathBuf,

	Version:Option<String>,

	Root:bool,

	/// The manifest's declared runtime dependencies, deduplicated by name.
	Dependencies:Vec<Edge>,
}

/// One dependency declaration of a package manifest.
#[derive(Clone)]
struct Edge {
	Name:String,

	Range:String,

	Optional:bool,
}

/// One resolved requirement edge: a top-level requirement (`Parent` is
/// `None`, possibly scoped) or a dependency of a package instance.
struct Demand {
	Parent:Option<usize>,

	Scope:Option<String>,

	Child:usize,

	Name:String,

	Range:String,
}

/// The installed packages visible through the workspace roots and their pnpm
/// virtual stores, indexed lazily by package name.
struct Catalog {
	Roots:Vec<PathBuf>,

	Entries:BTreeMap<String, Vec<Candidate>>,

	Virtual:BTreeMap<String, Vec<PathBuf>>,
}

impl Catalog {
	fn New(Roots:Vec<PathBuf>) -> Self {
		let mut Virtual:BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();

		for Root in &Roots {
			let Store = Root.join(".pnpm");

			let Ok(Entries) = std::fs::read_dir(&Store) else {
				continue;
			};

			let mut Names:Vec<(String, String)> = Vec::new();

			for Entry in Entries.flatten() {
				let EntryName = Entry.file_name().to_string_lossy().to_string();

				if let Some(Name) = Store_Name(&EntryName) {
					Names.push((Name, EntryName));
				}
			}

			Names.sort();

			for (Name, EntryName) in Names {
				let Directory =
					Store.join(&EntryName).join("node_modules").join(&Name);

				if Directory.join("package.json").is_file() {
					Virtual.entry(Name).or_default().push(Directory);
				}
			}
		}

		Self { Roots, Entries:BTreeMap::new(), Virtual }
	}

	/// Every installed candidate for `Name`: the workspace-root link first,
	/// then the pnpm virtual-store entries for that package name.
	fn Of(&mut self, Name:&str) -> &[Candidate] {
		if !self.Entries.contains_key(Name) {
			let mut Candidates:Vec<Candidate> = Vec::new();

			let mut Seen:Vec<PathBuf> = Vec::new();

			for Root in &self.Roots {
				Push_Candidate(
					Root.join(Name),
					true,
					&mut Seen,
					&mut Candidates,
				);
			}

			let Directories =
				self.Virtual.get(Name).cloned().unwrap_or_default();

			for Directory in Directories {
				Push_Candidate(Directory, false, &mut Seen, &mut Candidates);
			}

			self.Entries.insert(Name.to_string(), Candidates);
		}

		self.Entries.get(Name).map(Vec::as_slice).unwrap_or(&[])
	}
}

/// The package name encoded in a pnpm virtual-store entry directory name
/// (`@scope+name@1.2.3_peer@4.5.6` -> `@scope/name`).
fn Store_Name(Entry:&str) -> Option<String> {
	let At = match Entry.strip_prefix('@') {
		Some(Rest) => 1 + Rest.find('@')?,

		None => Entry.find('@')?,
	};

	let Encoded = &Entry[..At];

	if Encoded.is_empty() || Encoded == "@" {
		return None;
	}

	Some(Encoded.replace('+', "/"))
}

/// Read one installed candidate, or `None` when the directory is not a
/// package.
fn Candidate_At(Directory:PathBuf, Root:bool) -> Option<Candidate> {
	if !Directory.join("package.json").is_file() {
		return None;
	}

	let RealDirectory =
		std::fs::canonicalize(&Directory).unwrap_or_else(|_| Directory.clone());

	let Manifest = std::fs::read_to_string(Directory.join("package.json"))
		.ok()
		.and_then(|Raw| serde_json::from_str::<serde_json::Value>(&Raw).ok());

	let Version = Manifest
		.as_ref()
		.and_then(|Parsed| Parsed.get("version"))
		.and_then(|Each| Each.as_str())
		.map(str::to_string);

	Some(Candidate { Directory, RealDirectory, Version, Manifest, Root })
}

/// Append one candidate unless its canonical package directory is already
/// listed.
fn Push_Candidate(
	Directory:PathBuf,

	Root:bool,

	Seen:&mut Vec<PathBuf>,

	Candidates:&mut Vec<Candidate>,
) {
	let Some(Candidate) = Candidate_At(Directory, Root) else {
		return;
	};

	if Seen.iter().any(|Each| Each == &Candidate.RealDirectory) {
		return;
	}

	Seen.push(Candidate.RealDirectory.clone());

	Candidates.push(Candidate);
}

/// Resolve the dependency closure of `Requirements` for the destination
/// `NodeModules` and, when `Scope_Root` is present, its scoped extension
/// copies. Pure resolution: prints nothing and writes nothing.
pub(crate) fn Plan(
	Requirements:&[Requirement],

	NodeModules:&Path,

	Scope_Root:Option<&Path>,

	Aliases:&[(String, String)],
) -> Resolved {
	let Roots = Roots();

	let mut Catalog = Catalog::New(Roots.clone());

	let mut Nodes:Vec<Node> = Vec::new();

	let mut Demands:Vec<Demand> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	let mut Warnings:Vec<String> = Vec::new();

	let mut Pending:Vec<usize> = Vec::new();

	// Host tool versions are looked up at most once per placement, and only
	// when a resolved package actually declares an engine constraint.
	let mut Node_Version:Option<Option<String>> = None;

	let mut Npm_Version:Option<Option<String>> = None;

	for Requirement in Requirements {
		let Range = Normalize_Range(&Requirement.Range);

		let Scope = match (Scope_Root.is_some(), Requirement.Scope.as_deref()) {
			(true, Some(Scope)) if Safe_Scope(Scope) => Some(Scope.to_string()),

			_ => None,
		};

		if Demands.iter().any(|Each| {
			Each.Parent.is_none()
				&& Each.Name == Requirement.Name
				&& Each.Range == Range
				&& Each.Scope == Scope
		}) {
			continue;
		}

		match Choose(&Requirement.Name, &Range, None, &mut Catalog) {
			Some(Candidate) => {
				// An alias target may be a pure re-export facade (for example
				// `@typescript/typescript6` forwards to `@typescript/old`, the
				// real `typescript@6` distribution). Place the real package
				// under the alias name so consumers that resolve
				// `node_modules/typescript/lib/...` as data see the compiler's
				// actual `lib/` tree.
				let Candidate = match Aliases
					.iter()
					.any(|(Package, _)| Package == &Requirement.Name)
				{
					true => Unwrap_Facade(&Candidate).unwrap_or(Candidate),

					false => Candidate,
				};

				let Child = Intern(
					Candidate,
					&Requirement.Name,
					&Roots,
					&mut Nodes,
					&mut Warnings,
					&mut Pending,
					&mut Node_Version,
					&mut Npm_Version,
				);

				Demands.push(Demand {
					Parent:None,

					Scope,

					Child,

					Name:Requirement.Name.clone(),

					Range,
				});
			},

			None => {
				if !Missing.contains(&Requirement.Name) {
					Missing.push(Requirement.Name.clone());
				}
			},
		}
	}

	while let Some(Parent) = Pending.pop() {
		let ParentReal = Nodes[Parent].RealDirectory.clone();

		let Edges = Nodes[Parent].Dependencies.clone();

		for Edge in Edges {
			let Range = Normalize_Range(&Edge.Range);

			match Choose(&Edge.Name, &Range, Some(&ParentReal), &mut Catalog) {
				Some(Candidate) => {
					// An optional dependency whose `os`/`cpu`/`libc`
					// constraints reject this host is never loaded here; skip
					// it even if it happens to be installed beside its parent.
					if Edge.Optional
						&& Candidate
							.Manifest
							.as_ref()
							.is_some_and(|Parsed| !HostCompatible(Parsed))
					{
						continue;
					}

					let Child = Intern(
						Candidate,
						&Edge.Name,
						&Roots,
						&mut Nodes,
						&mut Warnings,
						&mut Pending,
						&mut Node_Version,
						&mut Npm_Version,
					);

					if Demands.iter().any(|Each| {
						Each.Parent == Some(Parent) && Each.Name == Edge.Name
					}) {
						continue;
					}

					Demands.push(Demand {
						Parent:Some(Parent),

						Scope:None,

						Child,

						Name:Edge.Name.clone(),

						Range,
					});
				},

				None => {
					if !Edge.Optional && !Missing.contains(&Edge.Name) {
						Missing.push(Edge.Name.clone());
					}
				},
			}
		}
	}

	// A package that calls the extension API (`require('vscode')`) must load
	// from inside the consuming extension's directory: the extension host
	// attributes `vscode` imports to an extension by the requiring file's
	// path, and a shared `extensions/node_modules/<pkg>` file falls back to
	// `nullExtensionDescription` (every notification then shows "Null
	// Extension Description"). Mark packages that load `vscode` directly or
	// through a dependency so placement can scope them per extension.
	let mut Direct_Vscode:Vec<Option<bool>> = vec![None; Nodes.len()];

	let mut Loads_Vscode:Vec<bool> = vec![false; Nodes.len()];

	loop {
		let mut Changed = false;

		for Index in 0..Nodes.len() {
			if Loads_Vscode[Index] {
				continue;
			}

			let Direct = match Direct_Vscode[Index] {
				Some(Direct) => Direct,

				None => {
					let Direct = Requires_Vscode(&Nodes[Index].Directory);

					Direct_Vscode[Index] = Some(Direct);

					Direct
				},
			};

			let Transitive = Nodes[Index].Dependencies.iter().any(|Edge| {
				Demands
					.iter()
					.find(|Each| {
						Each.Parent == Some(Index) && Each.Name == Edge.Name
					})
					.is_some_and(|Each| Loads_Vscode[Each.Child])
			});

			if Direct || Transitive {
				Loads_Vscode[Index] = true;

				Changed = true;
			}
		}

		if !Changed {
			break;
		}
	}

	// One hoisted version per package name: the one satisfying the most
	// top-level requirements, then the most transitive demands.
	let mut Hoisted:BTreeMap<String, usize> = BTreeMap::new();

	let mut Names:Vec<String> =
		Demands.iter().map(|Each| Each.Name.clone()).collect();

	Names.sort();

	Names.dedup();

	for Name in &Names {
		let mut Children:Vec<usize> = Demands
			.iter()
			.filter(|Each| &Each.Name == Name)
			.map(|Each| Each.Child)
			.collect();

		Children.sort();

		Children.dedup();

		let mut Best:Option<usize> = None;

		for Child in Children {
			Best = match Best {
				None => Some(Child),

				Some(Current) => {
					match Better(Child, Current, Name, &Demands, &Nodes) {
						true => Some(Child),

						false => Some(Current),
					}
				},
			};
		}

		if let Some(Child) = Best {
			Hoisted.insert(Name.clone(), Child);
		}
	}

	let Placed_Name = |Name:&str| -> String {
		Aliases
			.iter()
			.find(|(Package, _)| Package == Name)
			.map(|(_, Alias)| Alias.clone())
			.unwrap_or_else(|| Name.to_string())
	};

	let mut Placements:BTreeMap<PathBuf, usize> = BTreeMap::new();

	let mut Ambiguous = false;

	for (Name, Child) in &Hoisted {
		let Target = NodeModules.join(Placed_Name(Name));

		match Placements.get(&Target).copied() {
			Some(Existing) if Existing != *Child => {
				Ambiguous = true;

				Warnings.push(format!(
					"package {Name} shares the destination {} with another \
					 package",
					Target.display()
				));
			},

			Some(_) => {},

			None => {
				Placements.insert(Target, *Child);
			},
		}
	}

	// The extension directories that can own a scoped placement. Used both to
	// place packages that load `vscode` and to check that a nested dependency
	// of such a package stays inside the same extension.
	let Scope_Roots:Vec<PathBuf> = match Scope_Root {
		Some(Root) => {
			let mut Scopes:Vec<String> = Demands
				.iter()
				.filter(|Each| Each.Parent.is_none())
				.filter_map(|Each| Each.Scope.clone())
				.collect();

			Scopes.sort();

			Scopes.dedup();

			Scopes.into_iter().map(|Scope| Root.join(Scope)).collect()
		},

		None => Vec::new(),
	};

	// A scoped requirement the hoisted version does not satisfy gets a
	// compatible copy in the extension's own `node_modules`, where Node
	// resolves it before the shared tree. The same scoped copy is forced for a
	// package that loads `vscode` (directly or transitively): the extension
	// host can only attribute its API calls when it resolves from inside the
	// extension directory.
	if let Some(Root) = Scope_Root {
		let mut Pairs:Vec<(String, String)> = Demands
			.iter()
			.filter(|Each| Each.Parent.is_none())
			.filter_map(|Each| {
				Each.Scope
					.as_ref()
					.map(|Scope| (Scope.clone(), Each.Name.clone()))
			})
			.collect();

		Pairs.sort();

		Pairs.dedup();

		for (Scope, Name) in Pairs {
			let HoistedChild = Hoisted.get(&Name).copied();

			let Relevant:Vec<usize> = Demands
				.iter()
				.filter(|Each| {
					Each.Parent.is_none()
						&& Each.Scope.as_deref() == Some(Scope.as_str())
						&& Each.Name == Name
				})
				.map(|Each| Each.Child)
				.collect();

			let Needs_Scope = Relevant.iter().any(|Child| Loads_Vscode[*Child]);

			if !Needs_Scope
				&& Relevant.iter().all(|Child| Some(*Child) == HoistedChild)
			{
				continue;
			}

			let mut Best:Option<usize> = None;

			for Child in &Relevant {
				let Count =
					Relevant.iter().filter(|Each| *Each == Child).count();

				Best = match Best {
					None => Some(*Child),

					Some(Current) => {
						let CurrentCount = Relevant
							.iter()
							.filter(|Each| *Each == &Current)
							.count();

						let Better = Count > CurrentCount
							|| (Count == CurrentCount
								&& Version_Order(
									Nodes[*Child]
										.Version
										.as_deref()
										.unwrap_or(""),
									Nodes[Current]
										.Version
										.as_deref()
										.unwrap_or(""),
								) == std::cmp::Ordering::Greater);

						match Better {
							true => Some(*Child),

							false => Some(Current),
						}
					},
				};
			}

			if let Some(Child) = Best {
				if Some(Child) != HoistedChild || Loads_Vscode[Child] {
					let Target =
						Root.join(&Scope).join("node_modules").join(&Name);

					match Placements.get(&Target).copied() {
						Some(Existing) if Existing != Child => {
							Ambiguous = true;

							Warnings.push(format!(
								"package {Name} has two conflicting scoped \
								 versions for {Scope}"
							));
						},

						Some(_) => {},

						None => {
							Placements.insert(Target, Child);
						},
					}
				}
			}
		}
	}

	// Nest a compatible version under every placed package whose declared
	// range the version Node would otherwise reach does not satisfy. New
	// nested copies can shadow a hoisted copy for packages already placed
	// beneath them, so iterate until nothing new is added.
	loop {
		let Snapshot:Vec<(PathBuf, usize)> = Placements
			.iter()
			.map(|(Path, Child)| (Path.clone(), *Child))
			.collect();

		let mut Added = false;

		for (Placed, Parent) in Snapshot {
			let Owner =
				Scope_Roots.iter().find(|Root| Placed.starts_with(Root));

			for Edge in &Nodes[Parent].Dependencies {
				let Some(Demand) = Demands.iter().find(|Each| {
					Each.Parent == Some(Parent) && Each.Name == Edge.Name
				}) else {
					continue;
				};

				let Child = Demand.Child;

				let Reached = Resolve_Placed(&Placed, &Edge.Name, &Placements);

				let Same = Reached.is_some_and(|(_, Found)| Found == Child);

				// A package inside an extension directory that (transitively)
				// loads `vscode` must resolve that package from inside the
				// same extension, otherwise the extension host attributes its
				// API calls to the null extension. Nest it under the placed
				// package even when the hoisted copy has the right version.
				let Attributed = Reached.is_some_and(|(Target, Found)| {
					Found == Child
						&& Owner.is_some_and(|Root| Target.starts_with(Root))
				});

				if Same
					&& (Owner.is_none() || !Loads_Vscode[Child] || Attributed)
				{
					continue;
				}

				let Target = Placed.join("node_modules").join(&Edge.Name);

				match Placements.get(&Target).copied() {
					Some(Existing) if Existing == Child => {},

					Some(_) => {},

					None => {
						Placements.insert(Target, Child);

						Added = true;
					},
				}
			}
		}

		if !Added {
			break;
		}
	}

	// Report every requirement whose declared range no chosen installed
	// version satisfies; placement still uses the best available candidate.
	let mut Reported:Vec<(usize, String)> = Vec::new();

	for Demand in &Demands {
		match Demand.Parent {
			None => {
				let Resolved_Child = match (&Demand.Scope, Scope_Root) {
					(Some(Scope), Some(Root)) => {
						Placements
							.get(
								&Root
									.join(Scope)
									.join("node_modules")
									.join(&Demand.Name),
							)
							.copied()
							.or_else(|| Hoisted.get(&Demand.Name).copied())
					},

					_ => Hoisted.get(&Demand.Name).copied(),
				};

				if let Some(Child) = Resolved_Child {
					if !Accepts(&Demand.Range, Nodes[Child].Version.as_deref())
					{
						Warnings.push(Range_Warning(
							&Demand.Name,
							&Demand.Range,
							&Nodes[Child].Version,
							"a built-in extension",
						));
					}
				}
			},

			Some(Parent) => {
				if Reported
					.iter()
					.any(|(Each, Name)| *Each == Parent && Name == &Demand.Name)
				{
					continue;
				}

				Reported.push((Parent, Demand.Name.clone()));

				if !Accepts(
					&Demand.Range,
					Nodes[Demand.Child].Version.as_deref(),
				) {
					let By = format!(
						"{}@{}",
						Nodes[Parent].Name,
						Nodes[Parent].Version.as_deref().unwrap_or("?")
					);

					Warnings.push(Range_Warning(
						&Demand.Name,
						&Demand.Range,
						&Nodes[Demand.Child].Version,
						&By,
					));
				}
			},
		}
	}

	let mut Packages:Vec<Placement> = Vec::with_capacity(Placements.len());

	for (Target, Child) in &Placements {
		let Node = &Nodes[*Child];

		Packages.push(Placement {
			Target:Target.clone(),

			Directory:Node.Directory.clone(),

			Name:Node.Name.clone(),

			Package:Node.Package.clone(),

			Version:Node.Version.clone(),
		});
	}

	Resolved { Packages, Missing, Warnings, Ambiguous }
}

/// Intern one candidate as a package instance, reporting its engine and peer
/// warnings once, and queue its dependencies for expansion.
fn Intern(
	Candidate:Candidate,

	Name:&str,

	Roots:&[PathBuf],

	Nodes:&mut Vec<Node>,

	Warnings:&mut Vec<String>,

	Pending:&mut Vec<usize>,

	Node_Version:&mut Option<Option<String>>,

	Npm_Version:&mut Option<Option<String>>,
) -> usize {
	if let Some(Index) = Nodes
		.iter()
		.position(|Each| Each.RealDirectory == Candidate.RealDirectory)
	{
		return Index;
	}

	let mut Dependencies:Vec<Edge> = Vec::new();

	if let Some(Parsed) = &Candidate.Manifest {
		// Engine mismatches and missing required peers are warnings, not
		// placement failures: npm reports `EBADENGINE`/peer warnings and
		// still installs the package.
		if Engines::Declares(Parsed) {
			let Node = match Engines::Declares_Node(Parsed) {
				true => {
					Node_Version.get_or_insert_with(Engines::Host_Node).clone()
				},

				false => None,
			};

			let Npm = match Engines::Declares_Npm(Parsed) {
				true => {
					Npm_Version.get_or_insert_with(Engines::Host_Npm).clone()
				},

				false => None,
			};

			for Warning in
				Engines::Check(Parsed, Node.as_deref(), Npm.as_deref())
			{
				Warnings.push(format!("package {Name} {Warning}"));
			}
		}

		for Warning in Peers::Warnings(Parsed, &Candidate.RealDirectory, Roots)
		{
			Warnings.push(format!("package {Name} {Warning}"));
		}

		// The package's own runtime dependencies join the closure; its
		// optional dependencies join only when they resolve for this host.
		// `dependencies` is read first so a name present in both stays
		// required, matching the previous queue order.
		for (Field, ChildOptional) in
			[("dependencies", false), ("optionalDependencies", true)]
		{
			if let Some(Map) =
				Parsed.get(Field).and_then(|Each| Each.as_object())
			{
				for (Child, Range) in Map {
					if Dependencies.iter().any(|Each| Each.Name == *Child) {
						continue;
					}

					Dependencies.push(Edge {
						Name:Child.clone(),

						Range:Range.as_str().unwrap_or("*").to_string(),

						Optional:ChildOptional,
					});
				}
			}
		}
	}

	let Index = Nodes.len();

	let Package = Candidate
		.Manifest
		.as_ref()
		.and_then(|Parsed| Parsed.get("name"))
		.and_then(|Each| Each.as_str())
		.map(str::to_string)
		.unwrap_or_else(|| Name.to_string());

	Nodes.push(Node {
		Name:Name.to_string(),

		Package,

		Directory:Candidate.Directory,

		RealDirectory:Candidate.RealDirectory,

		Version:Candidate.Version,

		Root:Candidate.Root,

		Dependencies,
	});

	Pending.push(Index);

	Index
}

/// The real distribution behind a pure re-export facade.
///
/// A facade declares exactly one dependency as an npm alias and its `main`
/// module is only `module.exports = require("<dependency>");`. Resolving that
/// dependency from the facade's installed directory yields the package whose
/// files and manifest should be placed under the facade's (aliased) name.
/// Returns `None` for every other package and when the dependency cannot be
/// resolved, so the caller keeps the original candidate.
fn Unwrap_Facade(Candidate:&Candidate) -> Option<Candidate> {
	let Parsed = Candidate.Manifest.as_ref()?;

	let Main = Parsed.get("main")?.as_str()?.trim();

	let Relative = Main.trim_start_matches("./");

	if Relative.is_empty() || Relative.contains("..") {
		return None;
	}

	let Dependencies = Parsed.get("dependencies")?.as_object()?;

	if Dependencies.len() != 1 {
		return None;
	}

	let (Name, Range) = Dependencies.iter().next()?;

	Range.as_str()?.strip_prefix("npm:")?;

	let Text =
		std::fs::read_to_string(Candidate.Directory.join(Relative)).ok()?;

	let Text = Text.trim();

	let Double = format!("module.exports = require(\"{Name}\");");

	let Single = format!("module.exports = require('{Name}');");

	if Text != Double && Text != Single {
		return None;
	}

	let Directory = ResolveFrom(&Candidate.RealDirectory, Name)?;

	let Real = Candidate_At(Directory, false)?;

	match Real.RealDirectory == Candidate.RealDirectory {
		true => None,

		false => Some(Real),
	}
}

/// Resolve one requirement to an installed candidate. A pnpm virtual-store
/// sibling of the requiring package wins when it satisfies the range; a
/// workspace-root candidate wins over the virtual store when it satisfies;
/// otherwise the highest satisfying installed version is chosen. When no
/// installed version satisfies the range the local sibling (if any), then the
/// workspace-root version, then the highest candidate is returned so the
/// caller can still place something and report the mismatch.
fn Choose(
	Name:&str,

	Range:&str,

	Parent:Option<&Path>,

	Catalog:&mut Catalog,
) -> Option<Candidate> {
	let Range = Normalize_Range(Range);

	let mut Local:Option<Candidate> = None;

	if let Some(Parent) = Parent {
		if let Some(Directory) = ResolveFrom(Parent, Name) {
			if let Some(Candidate) = Candidate_At(Directory, false) {
				if Accepts(&Range, Candidate.Version.as_deref()) {
					return Some(Candidate);
				}

				Local = Some(Candidate);
			}
		}
	}

	let All = Catalog.Of(Name);

	let Satisfying:Vec<&Candidate> = All
		.iter()
		.filter(|Each| Accepts(&Range, Each.Version.as_deref()))
		.collect();

	if let Some(Best) = Pick(&Range, &Satisfying) {
		return Some((*Best).clone());
	}

	if let Some(Local) = Local {
		return Some(Local);
	}

	if let Some(Root) = All.iter().find(|Each| Each.Root) {
		return Some((*Root).clone());
	}

	All.iter()
		.max_by(|A, B| {
			Version_Order(
				A.Version.as_deref().unwrap_or(""),
				B.Version.as_deref().unwrap_or(""),
			)
		})
		.cloned()
}

/// Pick the best candidate among those that satisfy the range: an exact
/// version pin first, then the workspace-root link, then the highest version.
fn Pick<'a>(Range:&str, Candidates:&[&'a Candidate]) -> Option<&'a Candidate> {
	if Candidates.is_empty() {
		return None;
	}

	if let Some(Exact) = Candidates.iter().find(|Each| {
		Each.Version.as_deref().is_some_and(|Version| Exact_Pin(Range, Version))
	}) {
		return Some(*Exact);
	}

	if let Some(Root) = Candidates.iter().find(|Each| Each.Root) {
		return Some(*Root);
	}

	Candidates
		.iter()
		.max_by(|A, B| {
			Version_Order(
				A.Version.as_deref().unwrap_or(""),
				B.Version.as_deref().unwrap_or(""),
			)
		})
		.copied()
}

/// Whether candidate `A` is a better hoisted version for `Name` than `B`:
/// shared top-level requirements first, then scoped top-level requirements,
/// then all demands, then the workspace-root link, then the higher version.
fn Better(
	A:usize,

	B:usize,

	Name:&str,

	Demands:&[Demand],

	Nodes:&[Node],
) -> bool {
	let Score = |Child:usize| -> (usize, usize, usize) {
		let Shared = Demands
			.iter()
			.filter(|Each| {
				Each.Name == Name
					&& Each.Parent.is_none()
					&& Each.Scope.is_none()
					&& Each.Child == Child
			})
			.count();

		let Top = Demands
			.iter()
			.filter(|Each| {
				Each.Name == Name
					&& Each.Parent.is_none()
					&& Each.Child == Child
			})
			.count();

		let Total = Demands
			.iter()
			.filter(|Each| Each.Name == Name && Each.Child == Child)
			.count();

		(Shared, Top, Total)
	};

	let (AShared, ATop, ATotal) = Score(A);

	let (BShared, BTop, BTotal) = Score(B);

	if AShared != BShared {
		return AShared > BShared;
	}

	if ATop != BTop {
		return ATop > BTop;
	}

	if ATotal != BTotal {
		return ATotal > BTotal;
	}

	if Nodes[A].Root != Nodes[B].Root {
		return Nodes[A].Root;
	}

	match Version_Order(
		Nodes[A].Version.as_deref().unwrap_or(""),
		Nodes[B].Version.as_deref().unwrap_or(""),
	) {
		std::cmp::Ordering::Greater => true,

		std::cmp::Ordering::Less => false,

		std::cmp::Ordering::Equal => Nodes[A].Directory < Nodes[B].Directory,
	}
}

/// The node Node-style resolution from the placed directory `From` reaches
/// for the bare specifier `Name`, among the planned placements: the nearest
/// `<ancestor>/node_modules/<Name>` (including the virtual-store-style
/// sibling when an ancestor is itself a `node_modules` directory). Returns the
/// reached target path and node index.
fn Resolve_Placed<'a>(
	From:&Path,

	Name:&str,

	Placements:&'a BTreeMap<PathBuf, usize>,
) -> Option<(&'a PathBuf, usize)> {
	let mut Cursor = Some(From);

	while let Some(Directory) = Cursor {
		let Candidate = Directory.join("node_modules").join(Name);

		if let Some((Target, Node)) = Placements.get_key_value(&Candidate) {
			return Some((Target, *Node));
		}

		if Directory.file_name().and_then(|Each| Each.to_str())
			== Some("node_modules")
		{
			let Sibling = Directory.join(Name);

			if let Some((Target, Node)) = Placements.get_key_value(&Sibling) {
				return Some((Target, *Node));
			}
		}

		Cursor = Directory.parent();
	}

	None
}

/// Whether any runtime JavaScript file of an installed package loads the
/// extension API (`vscode`) through `require`/`import`. Such a package must be
/// placed inside each consuming extension's own directory: the extension host
/// resolves the owning extension from the requiring file's path, and a hoisted
/// shared copy is attributed to `nullExtensionDescription`.
fn Requires_Vscode(Directory:&Path) -> bool {
	fn Scan(Path:&Path, Depth:usize) -> bool {
		if Depth > 12 {
			return false;
		}

		let Ok(Entries) = std::fs::read_dir(Path) else {
			return false;
		};

		for Entry in Entries.flatten() {
			let Ok(FileType) = Entry.file_type() else {
				continue;
			};

			let Name = Entry.file_name().to_string_lossy().to_ascii_lowercase();

			if FileType.is_dir() {
				if matches!(
					Name.as_str(),
					"node_modules" | ".git" | "test" | "tests" | "__tests__"
				) {
					continue;
				}

				if Scan(&Entry.path(), Depth + 1) {
					return true;
				}
			} else if FileType.is_file()
				&& (Name.ends_with(".js")
					|| Name.ends_with(".cjs")
					|| Name.ends_with(".mjs"))
				&& !Name.ends_with(".d.ts")
			{
				let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
					continue;
				};

				if Text.contains("require(\"vscode\")")
					|| Text.contains("require('vscode')")
					|| Text.contains("from \"vscode\"")
					|| Text.contains("from 'vscode'")
					|| Text.contains("import(\"vscode\")")
					|| Text.contains("import('vscode')")
					|| Text.contains("import \"vscode\"")
					|| Text.contains("import 'vscode'")
				{
					return true;
				}
			}
		}

		false
	}

	Scan(Directory, 0)
}

/// A trimmed range; an empty range is unconstrained.
fn Normalize_Range(Range:&str) -> String {
	let Trimmed = Range.trim();

	match Trimmed.is_empty() {
		true => String::from("*"),

		false => Trimmed.to_string(),
	}
}

/// Whether an extension scope is one safe path segment under the extensions
/// root.
fn Safe_Scope(Scope:&str) -> bool {
	!Scope.is_empty()
		&& Scope != "."
		&& Scope != ".."
		&& !Scope.contains(['/', '\\', ':', '\0'])
}

/// Whether `Range` accepts the installed `Version`; an unparseable range or
/// an unversioned package is accepted conservatively.
fn Accepts(Range:&str, Version:Option<&str>) -> bool {
	match Version {
		Some(Version) => {
			crate::Modules::Semver::Satisfies(Range, Version).unwrap_or(true)
		},

		None => true,
	}
}

/// Whether `Range` is the exact installed version `Version` (after trimming
/// a leading `=` or `v`), so a prerelease pin such as `0.0.2-205` prefers
/// `0.0.2-205` over another suffix with the same numeric core.
fn Exact_Pin(Range:&str, Version:&str) -> bool {
	let Range = Range.trim();

	let Range = Range.strip_prefix('=').unwrap_or(Range).trim();

	let Range = Range.strip_prefix('v').unwrap_or(Range);

	Range == Version.trim()
}

/// Order two installed version strings for candidate selection: numeric
/// components first, then a prerelease suffix (a release ranks above the same
/// core with a suffix), comparing suffix identifiers numerically when both
/// are numeric. Unparseable versions fall back to string order.
fn Version_Order(A:&str, B:&str) -> std::cmp::Ordering {
	let Key = |Text:&str| -> Option<(u64, u64, u64, Option<String>)> {
		let Text = Text.trim().trim_start_matches(['v', '=']);

		let Text = Text.split('+').next()?;

		let (Core, Pre) = match Text.split_once('-') {
			Some((Core, Pre)) => (Core, Some(Pre.to_string())),

			None => (Text, None),
		};

		let mut Parts = Core.split('.');

		let Major:u64 = Parts.next()?.parse().ok()?;

		let Minor:u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		let Patch:u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some((Major, Minor, Patch, Pre))
	};

	let (Some(AKey), Some(BKey)) = (Key(A), Key(B)) else {
		return A.cmp(B);
	};

	match (AKey.0, AKey.1, AKey.2).cmp(&(BKey.0, BKey.1, BKey.2)) {
		std::cmp::Ordering::Equal => {},

		Other => return Other,
	}

	match (&AKey.3, &BKey.3) {
		(None, None) => std::cmp::Ordering::Equal,

		(None, Some(_)) => std::cmp::Ordering::Greater,

		(Some(_), None) => std::cmp::Ordering::Less,

		(Some(APre), Some(BPre)) => {
			let mut Ait = APre.split('.');

			let mut Bit = BPre.split('.');

			loop {
				match (Ait.next(), Bit.next()) {
					(None, None) => return std::cmp::Ordering::Equal,

					(None, Some(_)) => return std::cmp::Ordering::Less,

					(Some(_), None) => return std::cmp::Ordering::Greater,

					(Some(APart), Some(BPart)) => {
						let Order = match (
							APart.parse::<u64>(),
							BPart.parse::<u64>(),
						) {
							(Ok(APart), Ok(BPart)) => APart.cmp(&BPart),

							_ => APart.cmp(BPart),
						};

						if Order != std::cmp::Ordering::Equal {
							return Order;
						}
					},
				}
			}
		},
	}
}

/// The warning for a requirement no installed version satisfies.
fn Range_Warning(
	Name:&str,

	Range:&str,

	Version:&Option<String>,

	By:&str,
) -> String {
	let Installed = match Version {
		Some(Version) => Version.clone(),

		None => String::from("an unversioned package"),
	};

	format!(
		"package {Name}@{Range} required by {By} has no installed version \
		 satisfying the range; using {Installed}"
	)
}

/// Whether a package's `os`/`cpu`/`libc` constraints accept the host.
fn HostCompatible(Manifest:&serde_json::Value) -> bool {
	Constraint(Manifest, "os", HostPlatform())
		&& Constraint(Manifest, "cpu", HostArchitecture())
		&& Constraint(Manifest, "libc", HostLibc())
}

/// Node's package constraint rule: a positive list must match at least one
/// entry, and any `!`-prefixed entry that matches rejects the host.
fn Constraint(Manifest:&serde_json::Value, Field:&str, Host:&str) -> bool {
	let Some(List) = Manifest.get(Field).and_then(|Each| Each.as_array())
	else {
		return true;
	};

	let mut Positive = false;

	let mut Matched = false;

	for Each in List.iter().filter_map(|Each| Each.as_str()) {
		if let Some(Excluded) = Each.strip_prefix('!') {
			if Excluded == Host {
				return false;
			}
		} else {
			Positive = true;

			if Each == Host {
				Matched = true;
			}
		}
	}

	!Positive || Matched
}

/// `process.platform` spelling of the host OS.
fn HostPlatform() -> &'static str {
	match std::env::consts::OS {
		"windows" => "win32",

		"macos" => "darwin",

		Other => Other,
	}
}

/// `process.arch` spelling of the host CPU architecture.
fn HostArchitecture() -> &'static str {
	match std::env::consts::ARCH {
		"x86_64" => "x64",

		"aarch64" => "arm64",

		"x86" => "ia32",

		Other => Other,
	}
}

/// The C library an optional native package would link against.
fn HostLibc() -> &'static str {
	if cfg!(target_env = "musl") { "musl" } else { "glibc" }
}

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use super::{
	Engines,
	Exclusions::Fn as Exclusions,
	Peers,
	ResolveFrom::Fn as ResolveFrom,
	Roots::Fn as Roots,
};
