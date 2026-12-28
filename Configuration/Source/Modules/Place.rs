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
//!   runtime JavaScript, detected by the shared OXC
//!   `Syntactic::TypeScript::Rewrite::Import_Specifier::Fn` walk (static
//!   imports/exports, literal dynamic `import()` and literal `require()`), and
//!   every package that transitively depends on one, inside each consuming
//!   extension's own directory (`<Root>/<scope>/node_modules/...`), even when
//!   the hoisted copy would satisfy the declared range. The extension host
//!   attributes `vscode` imports to an extension by the requiring file's path;
//!   a shared `extensions/node_modules` copy falls back to
//!   `nullExtensionDescription`, which makes every notification from e.g.
//!   `vscode-languageclient` show "Null Extension Description" (mechanism:
//!   `Requires_VSCode` and `Loads_VSCode`).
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

/// Place every package in the closure of range-bearing `Requirements` into
/// `Destination`, hoisting the installed version that satisfies the declared
/// range of each top-level requirement. `Destination` is the `node_modules`
/// directory itself.
pub fn Fn(
	Requirements:&[Requirement],

	Destination:&Path,

	Aliases:&[(String, String)],
) -> anyhow::Result<()> {

	let Resolved = Plan(Requirements, Destination, None, Aliases);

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
pub(crate) fn Publish(
	Resolved:Resolved,

	Destination:&Path,
) -> anyhow::Result<()> {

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

/// One dependency declaration of a package manifest (shared manifest reader).
type Edge = crate::Modules::Manifest::Declared;

/// One resolved requirement edge: a top-level requirement (`Parent` is
/// `None`, possibly scoped) or a dependency of a package instance.
struct Demand {

	Parent:Option<usize>,

	Scope:Option<String>,

	Child:usize,

	Name:String,

	Range:String,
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
		let Range = Semver::Normalize_Range(&Requirement.Range);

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
					true => {
						super::Alias::Unwrap(&Candidate).unwrap_or(Candidate)
					},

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
			let Range = Semver::Normalize_Range(&Edge.Range);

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
	let mut Direct_VSCode:Vec<Option<bool>> = vec![None; Nodes.len()];

	let mut Loads_VSCode:Vec<bool> = vec![false; Nodes.len()];

	loop {
		let mut Changed = false;

		for Index in 0..Nodes.len() {
			if Loads_VSCode[Index] {
				continue;
			}

			let Direct = match Direct_VSCode[Index] {
				Some(Direct) => Direct,

				None => {
					let Direct = Requires_VSCode(&Nodes[Index].Directory);

					Direct_VSCode[Index] = Some(Direct);

					Direct
				},
			};

			let Transitive = Nodes[Index].Dependencies.iter().any(|Edge| {
				Demands
					.iter()
					.find(|Each| {
						Each.Parent == Some(Index) && Each.Name == Edge.Name
					})
					.is_some_and(|Each| Loads_VSCode[Each.Child])
			});

			if Direct || Transitive {
				Loads_VSCode[Index] = true;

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

	let mut Placements:BTreeMap<PathBuf, usize> = BTreeMap::new();

	let mut Ambiguous = false;

	for (Name, Child) in &Hoisted {
		let Target = NodeModules.join(super::Alias::Placed_Name(Aliases, Name));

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

			let Needs_Scope = Relevant.iter().any(|Child| Loads_VSCode[*Child]);

			if !Needs_Scope
				&& Relevant.iter().all(|Child| Some(*Child) == HoistedChild)

			{
				continue;
			}

			let mut Best:Option<usize> = None;

			for Child in &Relevant {
				let Count = R!(Counted(Relevant, |Each| *Each == Child));

				Best = match Best {
					None => Some(*Child),

					Some(Current) => {
						let CurrentCount = Relevant
							.iter()
							.filter(|Each| *Each == &Current)
							.count();

						let Better = Count > CurrentCount
							|| (Count == CurrentCount
								&& Semver::Version_Order(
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
				if Some(Child) != HoistedChild || Loads_VSCode[Child] {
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
					&& (Owner.is_none() || !Loads_VSCode[Child] || Attributed)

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
					if !Semver::Accepts(
						&Demand.Range,

						Nodes[Child].Version.as_deref(),
					) {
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

				if !Semver::Accepts(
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
		// The shared manifest reader keeps `dependencies` first so a name
		// present in both stays required.
		Dependencies = crate::Modules::Manifest::Dependencies(Parsed);
	}

	let Index = Nodes.len();

	let Package = Candidate
		.Manifest
		.as_ref()
		.and_then(
			|Parsed| R!(Parsed |> Key("name") |> Texted |> Map(str::to_string)),
		)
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

	let Range = Semver::Normalize_Range(Range);

	let mut Local:Option<Candidate> = None;

	if let Some(Parent) = Parent {
		if let Some(Directory) = ResolveFrom(Parent, Name) {
			if let Some(Candidate) = Candidate_At(Directory, false) {
				if Semver::Accepts(&Range, Candidate.Version.as_deref()) {
					return Some(Candidate);
				}

				Local = Some(Candidate);
			}
		}
	}

	let All = Catalog.Of(Name);

	let Satisfying:Vec<&Candidate> = All
		.iter()
		.filter(|Each| Semver::Accepts(&Range, Each.Version.as_deref()))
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
			Semver::Version_Order(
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
		Each.Version
			.as_deref()
			.is_some_and(|Version| Semver::Exact_Pin(Range, Version))
	}) {
		return Some(*Exact);
	}

	if let Some(Root) = Candidates.iter().find(|Each| Each.Root) {
		return Some(*Root);
	}

	Candidates
		.iter()
		.max_by(|A, B| {
			Semver::Version_Order(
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

	match Semver::Version_Order(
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
fn Requires_VSCode(Directory:&Path) -> bool {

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

				// Cheap prefilter: a module that never spells `vscode` cannot
				// import it. The decision itself is the shared OXC specifier
				// walk, so comments, strings and reformatted imports cannot
				// fake or hide the extension API edge.
				if !Text.contains("vscode") {
					continue;
				}

				let Path = Entry.path();

				let Specifiers =
					Syntactic::TypeScript::Rewrite::Import_Specifier::Fn(
						&Text, &Path,
					);

				if Specifiers.iter().any(|Each| Each == "vscode") {
					return true;
				}
			}
		}

		false
	}

	Scan(Directory, 0)
}

/// Whether an extension scope is one safe path segment under the extensions
/// root.
fn Safe_Scope(Scope:&str) -> bool {

	!Scope.is_empty()

		&& Scope != "."
		&& Scope != ".."
		&& !Scope.contains(['/', '\\', ':', '\0'])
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

	Constraint(Manifest, "os", super::Host_Platform::OS())

		&& Constraint(Manifest, "cpu", super::Host_Platform::Architecture())

		&& Constraint(Manifest, "libc", super::Host_Platform::Libc())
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

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use super::{
	Engines,
	Exclusions::Fn as Exclusions,
	Installed::{Candidate, Candidate_At, Catalog},
	Peers,
	ResolveFrom::Fn as ResolveFrom,
	Roots::Fn as Roots,
	Semver,
};
