//! # Extension::Compile: compile built-in extension sources
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Result<()>`: compiles every built-in extension
//!   whose manifest declares a per-file `out/` `main` or `browser` entry from
//!   its `src/` tree, counting already-built, missing and bundled extensions,
//!   then emits each per-file `out/` module tree as CommonJS, matching upstream
//!   VS Code's extension compilation.
//! - Leaves a package whose nearest manifest declares `"type": "module"` as ESM
//!   instead of converting its `out/` tree to CommonJS, so an upstream ESM
//!   extension keeps its static `import`/`export` syntax,
//!   `createRequire(import.meta.url)` and `import.meta.url` for Node's ESM
//!   loader (the restored `github` built-in).
//! - Also compiles a nested `<extension>/server/package.json` whose `main` is a
//!   per-file `out/` entry from `server/src` to `server/out` as ESM. The
//!   json/css/html language servers are separate `"type": "module"` Node
//!   packages, so their tree is never passed through the client CommonJS
//!   conversion.
//! - Bundles the declared notebook renderer and preview scripts through
//!   `Extension::Webview` (the built-in notebook output renderer, the ipynb
//!   cell-attachment renderer and browser serializer worker, the markdown-it
//!   notebook renderer and the markdown/simple-browser preview scripts).
//! - Refuses a read or compile failure with an error (mechanism:
//!   `anyhow::Result`/`?`).
//! - Repairs a stale ESM `out/` tree left by an earlier build by converting
//!   every module in that tree to CommonJS, so an incremental build does not
//!   keep shipping `__dirname`/`require` failures.
//! - With `LAND_REACTOR_BUILD=1`, each per-file `out/` tree whose existing
//!   `.js` files are exactly its compiled outputs is content-addressed through
//!   `Incremental` and the Rest build cache: an unchanged source tree, options
//!   and generator with verified final CommonJS outputs skips both the
//!   TypeScript compile and Rolldown; a missing or altered output is restored
//!   atomically from the cached tree object or recompiled. Without the gate
//!   every existing path runs unchanged.
//!
//! ## Limits
//!
//! - A declared browser entry under `dist/browser/` is bundled by
//!   `Extension::Browser` from the compiled per-file `out/` module; any other
//!   entry outside `out/` (a `dist/` bundle) is counted, not guessed at.
//! - ESM package trees are never repaired to CommonJS: a stale-ESM repair
//!   applies only to packages without a `"type": "module"` manifest. The
//!   incremental cache records their ESM outputs unchanged.
//! - An entry that already exists is counted without recompiling its
//!   TypeScript; its module tree is still converted if it is stale ESM. Under
//!   the cache gate a miss or source change recompiles that tree instead.
//! - A per-file `out/` tree whose modules require Rolldown's shared runtime
//!   helper while the helper is missing is recompiled before conversion, so a
//!   previously restored tree cannot keep shipping dangling `require`s.
//! - Relative JSON requires (`require('../package.json')`) stay native Node
//!   `require` calls in the CommonJS output. Rolldown is told to leave JSON
//!   specifiers external instead of resolving them as bundled modules, which
//!   rewrote them to a `./package.json.js` file that was never emitted.
//! - Trees with extra `.js` files (a prebuilt asset or a stale output for a
//!   removed source), and trees with no `.ts` source, stay on the existing
//!   scan-and-convert path rather than being cached.
//! - Runtime package placement, artifact placement and manifest derivation are
//!   external side-effect stages and are not cached here; only the extension
//!   compile and CommonJS conversion outputs are.

/// Compile every built-in extension whose manifest declares a per-file `out/`
/// entry point, from its own `src/` tree.
///
/// A built-in extension declares a node `main` and/or a web `browser` entry,
/// either under `out/` (`./out/main`, `./out/extension`) or under a nested
/// client tree (`./client/out/node/htmlClientMain`). Both fields are read:
/// the node host runs `main` and the web workbench runs `browser`. The source
/// root is the directory before `out/` with `src` in place of `out`: `out/`
/// reads `src/`, `client/out/` reads `client/src/`. Each root compiles with the
/// same compiler the editor tree uses; an entry outside `out/` (a `dist/`
/// bundle) is counted, not guessed at. An entry that already exists is counted
/// without recompiling. Every per-file `out/` tree is then emitted as
/// CommonJS through Rolldown's preserved-module mode, matching upstream
/// VS Code's CommonJS extension output and keeping Node's `__dirname`,
/// `require`, and extensionless package resolution intact.
///
/// # Errors
///
/// Returns an error when the extension root cannot be read or the compiler
/// fails on an extension source tree.
pub async fn Fn(Paths:&Layout::Struct) -> Result<()> {
	let Context = Rest_Cache::Context::For_Target(Path::new(Paths.Target));

	Run(Paths, Context.as_ref()).await
}

/// Run the extension compile with an optional cache context; `None` is the
/// default (gate off) path, byte-for-byte the pre-cache behaviour.
async fn Run(
	Paths:&Layout::Struct,

	Context:Option<&Rest_Cache::Context>,
) -> Result<()> {
	let Base = Path::new(Paths.Target).join(Paths.Extension);

	if let Some(Context) = Context {
		return Run_Gated(&Base, Context).await;
	}

	let mut Built = 0usize;

	let mut Ready = 0usize;

	let mut Bundled = 0usize;

	let mut Missing = 0usize;

	for Each in std::fs::read_dir(&Base)? {
		let Directory = Each?.path();

		if !Directory.is_dir() {
			continue;
		}

		if !Directory.join("package.json").is_file() {
			continue;
		}

		let Some(Parsed) = crate::Modules::Manifest::Read_At(&Directory) else {
			continue;
		};

		let DirectoryName = Directory
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("?")
			.to_string();

		// The node host runs `main`; the web workbench runs `browser`. Both
		// may be per-file `out/` entries or `dist/` bundles.
		let mut Entries:Vec<String> = Vec::new();

		for Field in ["main", "browser"] {
			if let Some(Text) = Hosted::JSON::Field::Str::Fn(&Parsed, Field) {
				let Text = Text.trim().to_string();

				if !Text.is_empty() && !Entries.contains(&Text) {
					Entries.push(Text);
				}
			}
		}

		for Entry in Entries {
			let Relative = Hosted::Path::Module::Fn(&Entry);

			if Relative.is_empty() {
				continue;
			}

			// `out/...` reads `src/`; `client/out/...` reads `client/src/`.
			let Some((Source, Output)) = Roots::Fn(&Directory, &Relative)
			else {
				// A declared browser entry under `dist/browser/` is produced
				// by `Extension::Browser` from its compiled per-file module.
				if crate::Extension::Browser::Entry(&Directory, &Relative)
					.is_some()
				{
					continue;
				}

				if Directory.join(&Relative).exists()
					|| Directory.join(format!("{}.js", Relative)).exists()
				{
					Ready += 1;
				} else {
					Bundled += 1;
				}

				continue;
			};

			// Already built (incremental run): the entry or its `.js` is
			// there and its tree still has Rolldown's shared runtime helper
			// when its modules require it.
			if (Directory.join(&Relative).exists()
				|| Directory.join(format!("{}.js", Relative)).exists())
				&& !Runtime_Missing(&Output)
				&& !Esm_Entry_Stale(&Directory, &Relative, &Output)
			{
				Ready += 1;

				continue;
			}

			if !Source.is_dir() {
				Missing += 1;

				println!(
					"extensions	warn: {} declares main/browser {} but has \
					 no {}",
					DirectoryName,
					Relative,
					Source.display()
				);

				continue;
			}

			crate::Compiler::Lifecycle::Run::Fn::Fn(
				crate::Configuration::Request::Compile::Struct::Fn(
					vec![vec![R!(Source |> Lossy)]],
					vec![
						"node_modules".to_string(),
						".d.ts".to_string(),
						"/test/".to_string(),
						"test-all.ts".to_string(),
					],
					R!(Output |> Lossy),
				),
				false,
			)
			.await?;

			Built += 1;
		}

		if let Some(Server) = Server_Project(&Directory) {
			if Server.Source.is_dir()
				&& !(Server.Entry.exists()
					|| Server.Entry.with_extension("js").exists())
			{
				Compile_Tree(&Server.Source, &Server.Output).await?;

				Built += 1;
			}
		}
	}

	let (Trees, Modules) = CommonJsAll(&Base).await?;

	Adapt_Git_Worktree(&Base)?;

	let Browser = crate::Extension::Browser::Fn(&Base).await?;

	let Webview = crate::Extension::Webview::Fn(&Base).await?;

	println!("extensions	commonjs trees={} modules={}", Trees, Modules);

	println!("extensions	browser bundles={}", Browser);

	println!("extensions	webview bundles={}", Webview);

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Ok(())
}

/// One compiled tree waiting for CommonJS conversion and recording.
struct Pending_Tree {
	Out:PathBuf,

	Expected:Vec<String>,

	Session:Rest_Cache::Tree_Session,
}

/// Compile one extension source tree into its output tree with the editor's
/// compiler and the extension exclusions.
async fn Compile_Tree(Source:&Path, Output:&Path) -> Result<()> {
	crate::Compiler::Lifecycle::Run::Fn::Fn(
		crate::Configuration::Request::Compile::Struct::Fn(
			vec![vec![R!(Source |> Lossy)]],
			vec![
				"node_modules".to_string(),
				".d.ts".to_string(),
				"/test/".to_string(),
				"test-all.ts".to_string(),
			],
			R!(Output |> Lossy),
		),
		false,
	)
	.await?;

	Ok(())
}

/// One nested `<extension>/server/package.json` subproject whose `main` is a
/// per-file `out/` entry: the json/css/html language servers.
struct Server_Tree {
	Source:PathBuf,

	Output:PathBuf,

	/// Declared `main` under the server directory (extensionless in upstream).
	Entry:PathBuf,
}

/// Resolve the nested server subproject of one built-in extension, when it
/// declares a per-file `out/` `main`. A `dist/` main or absent manifest is
/// not a per-file server tree and answers `None`.
fn Server_Project(Directory:&Path) -> Option<Server_Tree> {
	let Server = Directory.join("server");

	let Parsed = crate::Modules::Manifest::Read_At(&Server)?;

	let Main = crate::Modules::Manifest::Text(&Parsed, "main")?;

	let Main = Main.trim();

	let Relative = Hosted::Path::Module::Fn(Main);

	if Relative.is_empty() {
		return None;
	}

	let (Source, Output) = Roots::Fn(&Server, &Relative)?;

	Some(Server_Tree { Source, Output, Entry:Server.join(&Relative) })
}

/// Lexically normalized absolute key for one output tree, independent of
/// whether the directory already exists.
fn Tree_Key(Out:&Path) -> PathBuf {
	let Absolute = if Out.is_absolute() {
		Out.to_path_buf()
	} else {
		std::env::current_dir()
			.map(|CWD| CWD.join(Out))
			.unwrap_or_else(|_| Out.to_path_buf())
	};

	let mut Clean = PathBuf::new();

	for Component in Absolute.components() {
		match Component {
			std::path::Component::CurDir => {},

			std::path::Component::ParentDir => {
				let _ = Clean.pop();
			},

			Other => Clean.push(Other.as_os_str()),
		}
	}

	Clean
}

/// Record a compiled tree's final post-CommonJS outputs; best effort, a
/// missing output leaves the tree unrecorded for the next run to rebuild.
fn Finalize(Tree:Pending_Tree, Context:&Rest_Cache::Context) {
	let Some(Archive) = Incremental::Archive_Of(&Tree.Out, &Tree.Expected)
	else {
		Rest_Cache::Trace(
			Context,
			&format!(
				"extension-tree not recorded (output incomplete): {}",
				Tree.Out.display()
			),
		);

		return;
	};

	Tree.Session.Finish(&Archive);

	Rest_Cache::Trace(
		Context,
		&format!("extension-tree recorded: {}", Tree.Out.display()),
	);
}

/// Convert every non-verified extension tree to CommonJS when stale ESM is
/// present, then record each compiled tree's final outputs.
async fn Convert_All(
	Base:&Path,

	Verified:&BBTreeSet<PathBuf>,

	Pending:&mut BBTreeMap<PathBuf, Pending_Tree>,

	Context:&Rest_Cache::Context,
) -> Result<(usize, usize)> {
	let mut Trees = 0usize;

	let mut Modules = 0usize;

	let mut Seen:BBTreeSet<PathBuf> = BBTreeSet::new();

	// Trees are adapted only after every pending tree has been converted to
	// CommonJS: adapting git's still-ESM `out/git.js` before Rolldown converts
	// it would let the converter strip the adaptation marker.
	let mut Deferred:Vec<Pending_Tree> = Vec::new();

	for Entry in std::fs::read_dir(Base)?.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		for Out in [Directory.join("out"), Directory.join("client").join("out")]
		{
			if !Out.is_dir() {
				continue;
			}

			let Key = Tree_Key(&Out);

			if !Seen.insert(Key.clone()) {
				continue;
			}

			if Verified.contains(&Key) {
				continue;
			}

			let (Count, Converted) = CommonJsTree(&Out).await?;

			if Converted {
				Trees += 1;

				Modules += Count;
			}

			if let Some(Tree) = Pending.remove(&Key) {
				Deferred.push(Tree);
			}
		}
	}

	// A declared entry may name a nested `<prefix>/out/` tree outside the two
	// standard locations; convert and record it too.
	let Remaining:Vec<PathBuf> = Pending.keys().cloned().collect();

	for Key in Remaining {
		let Some(Tree) = Pending.remove(&Key) else {
			continue;
		};

		let (Count, Converted) = CommonJsTree(&Tree.Out).await?;

		if Converted {
			Trees += 1;

			Modules += Count;
		}

		Deferred.push(Tree);
	}

	Adapt_Git_Worktree(Base)?;

	for Tree in Deferred {
		Finalize(Tree, Context);
	}

	Ok((Trees, Modules))
}

/// Cache-gated extension compile: a verified final tree skips compile and
/// conversion, a missing or altered output is restored from its tree object or
/// recompiled, and a source/option/generator change is a miss that recompiles.
async fn Run_Gated(Base:&Path, Context:&Rest_Cache::Context) -> Result<()> {
	let mut Built = 0usize;

	let mut Ready = 0usize;

	let mut Bundled = 0usize;

	let mut Missing = 0usize;

	let mut Verified:BBTreeSet<PathBuf> = BBTreeSet::new();

	let mut Pending:BBTreeMap<PathBuf, Pending_Tree> = BBTreeMap::new();

	let mut Decided:BBTreeSet<PathBuf> = BBTreeSet::new();

	for Each in std::fs::read_dir(Base)? {
		let Directory = Each?.path();

		if !Directory.is_dir() {
			continue;
		}

		if !Directory.join("package.json").is_file() {
			continue;
		}

		let Some(Parsed) = crate::Modules::Manifest::Read_At(&Directory) else {
			continue;
		};

		let DirectoryName = Directory
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("?")
			.to_string();

		let mut Entries:Vec<String> = Vec::new();

		for Field in ["main", "browser"] {
			if let Some(Text) = Parsed.get(Field).and_then(|Each| Each.as_str())
			{
				let Text = Text.trim().to_string();

				if !Text.is_empty() && !Entries.contains(&Text) {
					Entries.push(Text);
				}
			}
		}

		for Entry in Entries {
			let Relative = Hosted::Path::Module::Fn(&Entry);

			if Relative.is_empty() {
				continue;
			}

			let Entry_Present = Directory.join(&Relative).exists()
				|| Directory.join(format!("{}.js", Relative)).exists();

			let Some((Source, Output)) = Roots::Fn(&Directory, &Relative)
			else {
				// A declared browser entry under `dist/browser/` is produced
				// by `Extension::Browser` from its compiled per-file module.
				if crate::Extension::Browser::Entry(&Directory, &Relative)
					.is_some()
				{
					continue;
				}

				if Entry_Present {
					Ready += 1;
				} else {
					Bundled += 1;
				}

				continue;
			};

			let Entry_Present = Entry_Present
				&& !Esm_Entry_Stale(&Directory, &Relative, &Output);

			if !Source.is_dir() {
				if Entry_Present {
					Ready += 1;
				} else {
					Missing += 1;

					println!(
						"extensions	warn: {} declares main/browser {} but \
						 has no {}",
						DirectoryName,
						Relative,
						Source.display()
					);
				}

				continue;
			}

			let Key = Tree_Key(&Output);

			if Decided.contains(&Key) {
				Ready += 1;

				continue;
			}

			let Planned = Incremental::Plan::Of(&Source, &Output);

			let Session =
				Planned.as_ref().and_then(|Plan| Plan.Session(Context));

			let (Some(Plan), Some(Session)) = (Planned, Session) else {
				if Entry_Present && !Runtime_Missing(&Output) {
					Ready += 1;
				} else {
					Compile_Tree(&Source, &Output).await?;

					Built += 1;
				}

				continue;
			};

			Decided.insert(Key.clone());

			let Current = Plan.Current();

			let Mutated = match Session.Begin(Current.as_deref()) {
				Rest_Cache::Decision::Hit => {
					Verified.insert(Key.clone());

					Ready += 1;

					false
				},

				Rest_Cache::Decision::Restore(Bytes) => {
					match Plan.Restore(&Bytes) {
						Ok(true) => {
							Verified.insert(Key.clone());

							Ready += 1;

							false
						},

						Ok(false) => true,

						Err(Cause) => return Err(Cause.into()),
					}
				},

				Rest_Cache::Decision::Compile => true,
			};

			if Mutated {
				Compile_Tree(&Source, &Output).await?;

				Built += 1;

				Pending.insert(
					Key,
					Pending_Tree {
						Out:Output,

						Expected:Plan.Expected,

						Session,
					},
				);
			}
		}

		// A nested language-server package is a separate Node ESM package:
		// compile it when its entry is missing and archive the final ESM tree
		// directly, never through the client CommonJS conversion.
		if let Some(Server) = Server_Project(&Directory) {
			if Server.Source.is_dir() {
				let Key = Tree_Key(&Server.Output);

				if Decided.contains(&Key) {
					Ready += 1;
				} else {
					let Entry_Present = Server.Entry.exists()
						|| Server.Entry.with_extension("js").exists();

					let Planned =
						Incremental::Plan::Of(&Server.Source, &Server.Output);

					let Session =
						Planned.as_ref().and_then(|Plan| Plan.Session(Context));

					match (Planned, Session) {
						(Some(Plan), Some(Session)) => {
							let Mutated = match Session
								.Begin(Plan.Current().as_deref())
							{
								Rest_Cache::Decision::Hit => {
									Ready += 1;

									false
								},

								Rest_Cache::Decision::Restore(Bytes) => {
									match Plan.Restore(&Bytes) {
										Ok(true) => {
											Ready += 1;

											false
										},

										Ok(false) => true,

										Err(Cause) => return Err(Cause.into()),
									}
								},

								Rest_Cache::Decision::Compile => true,
							};

							if Mutated {
								Compile_Tree(&Server.Source, &Server.Output)
									.await?;

								Built += 1;

								Finalize(
									Pending_Tree {
										Out:Server.Output,

										Expected:Plan.Expected,

										Session,
									},
									Context,
								);
							}
						},

						_ => {
							if Entry_Present {
								Ready += 1;
							} else {
								Compile_Tree(&Server.Source, &Server.Output)
									.await?;

								Built += 1;
							}
						},
					}
				}
			}
		}
	}

	let (Trees, Modules) =
		Convert_All(Base, &Verified, &mut Pending, Context).await?;

	Adapt_Git_Worktree(Base)?;

	let Browser = crate::Extension::Browser::Fn(Base).await?;

	let Webview = crate::Extension::Webview::Fn(Base).await?;

	println!("extensions	commonjs trees={} modules={}", Trees, Modules);

	println!("extensions	browser bundles={}", Browser);

	println!("extensions	webview bundles={}", Webview);

	println!(
		"extensions	{} compiled from src, {} already present, {} missing \
		 source, {} left to a bundler",
		Built, Ready, Missing, Bundled
	);

	Rest_Cache::Report();

	Ok(())
}

/// Adapt the staged upstream Git extension's worktree removal for Windows.
///
/// The Git extension's `Repository.deleteWorktree` calls `git worktree remove`
/// immediately after `git.close` returns. A short-lived git child process of
/// the closed repository can still have the worktree as its current directory
/// on Windows, so Git removes the worktree registration and then fails to
/// delete the directory with `Permission denied`. The upstream extension is
/// compiled from `Dependency/` and is not edited; this Land-owned post-compile
/// adaptation makes the emitted `git.js` retry briefly for the process to exit
/// and then finish removing the leftover directory after Git pruned the
/// worktree. The original anchor is matched exactly so an upstream output
/// change fails the build instead of silently dropping the adaptation.
fn Adapt_Git_Worktree(Base:&Path) -> std::io::Result<()> {
	const Original_Compact:&str = concat!(
		"async deleteWorktree(path, options) {\n",
		"\t\tconst args = [\"worktree\", \"remove\"];\n",
		"\t\tif (options?.force) args.push(\"--force\");\n",
		"\t\targs.push(path);\n",
		"\t\tawait this.exec(args);\n",
		"\t}",
	);

	const Original_Braced:&str = concat!(
		"async deleteWorktree(path, options) {\n",
		"\t\tconst args = [\"worktree\", \"remove\"];\n",
		"\t\tif (options?.force) {\n",
		"\t\t\targs.push(\"--force\");\n",
		"\t\t}\n",
		"\t\targs.push(path);\n",
		"\t\tawait this.exec(args);\n",
		"\t}",
	);

	const Adapted:&str = concat!(
		"async deleteWorktree(path, options) {\n",
		"\t\tconst args = [\"worktree\", \"remove\"];\n",
		"\t\tif (options?.force) {\n",
		"\t\t\targs.push(\"--force\");\n",
		"\t\t}\n",
		"\t\targs.push(path);\n",
		"\t\t// LAND_GIT_WORKTREE_RETRY: on Windows a short-lived git child process of a\n",
		"\t\t// repository that was just closed can still have the worktree as its\n",
		"\t\t// current directory. `git worktree remove` then fails with\n",
		"\t\t// \"failed to delete '<path>': Permission denied\" after it already\n",
		"\t\t// unregistered the worktree. Retry briefly so the process exits, then\n",
		"\t\t// finish deleting the leftover directory once git has pruned it.\n",
		"\t\tlet SawTransient = false;\n",
		"\t\tconst Deadline = Date.now() + 5000;\n",
		"\t\tfor (;;) {\n",
		"\t\t\ttry {\n",
		"\t\t\t\tawait this.exec(args);\n",
		"\t\t\t\treturn;\n",
		"\t\t\t} catch (err) {\n",
		"\t\t\t\tconst Stderr = String(err && err.stderr || \"\");\n",
		"\t\t\t\tconst Message = String(err && err.message || \"\");\n",
		"\t\t\t\tconst Text = Stderr + \" | \" + Message;\n",
		"\t\t\t\tconst Transient = /failed to delete .*: (?:Permission denied|Resource busy)|EBUSY|EPERM|being used by another process/i.test(Text);\n",
		"\t\t\t\tif (Transient) SawTransient = true;\n",
		"\t\t\t\tif (Transient && Date.now() < Deadline) {\n",
		"\t\t\t\t\tawait new Promise((resolve) => setTimeout(resolve, 100));\n",
		"\t\t\t\t\tcontinue;\n",
		"\t\t\t\t}\n",
		"\t\t\t\tif (SawTransient && fs.existsSync(path) && (Transient || /not a working tree/i.test(Text))) {\n",
		"\t\t\t\t\tawait fs.promises.rm(path, { recursive: true, force: true, maxRetries: 40, retryDelay: 100 });\n",
		"\t\t\t\t\treturn;\n",
		"\t\t\t\t}\n",
		"\t\t\t\tthrow err;\n",
		"\t\t\t}\n",
		"\t\t}\n",
		"\t}",
	);

	let File = Base.join("git").join("out").join("git.js");

	if !File.is_file() {
		return Ok(());
	}

	let Source = Hosted::Scan::File::Text(&File)?;

	if Source.contains({
		let Eliminated:&str = "LAND_GIT_WORKTREE_RETRY";

		Eliminated
	}) {
		return Ok(());
	}

	let Original = if Source.contains(Original_Braced) {
		Original_Braced
	} else if Source.contains(Original_Compact) {
		Original_Compact
	} else {
		return Err(std::io::Error::new(
			std::io::ErrorKind::InvalidData,
			format!(
				"git worktree adaptation anchor missing in {}",
				File.display()
			),
		));
	};

	Hosted::File::WriteChanged::Fn(
		&File,
		&Source.replacen(Original, Adapted, 1),
	)
	.map_err(std::io::Error::other)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&File);

	Ok(())
}

/// Convert every per-file extension `out/` tree that still carries ESM
/// syntax to CommonJS, returning the number of converted trees and modules.
async fn CommonJsAll(Base:&Path) -> Result<(usize, usize)> {
	let mut Trees = 0usize;

	let mut Modules = 0usize;

	for Entry in std::fs::read_dir(Base)?.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() || !Directory.join("package.json").is_file() {
			continue;
		}

		for Out in [Directory.join("out"), Directory.join("client").join("out")]
		{
			let (Count, Converted) = CommonJsTree(&Out).await?;

			if Converted {
				Trees += 1;

				Modules += Count;
			}
		}
	}

	Ok((Trees, Modules))
}

/// Whether any `.js` module under `Out` requires Rolldown's shared runtime
/// helper while that helper is missing. A tree restored without the helper is
/// still CommonJS, so the stale-ESM scan alone would skip it; compiling its
/// sources again emits ESM and the CommonJS conversion recreates the helper.
fn Runtime_Missing(Out:&Path) -> bool {
	if !Out.is_dir() {
		return false;
	}

	let mut Files = Vec::new();

	if CollectJs(Out, &mut Files).is_err() {
		return false;
	}

	// Rolldown can emit more than one shared helper (`runtime.js`,
	// `runtime2.js`, …). Check every referenced helper, not only `runtime.js`:
	// a tree whose modules require `runtime2.js` while only `runtime.js`
	// exists is incomplete and must be recompiled.
	for File in &Files {
		let Ok(Text) = Hosted::Scan::File::Text(File) else {
			continue;
		};

		let Text:&str = Text.as_ref();

		for (Needle, Separator) in [
			("_virtual/_rolldown/runtime", "/"),
			(r"_virtual\_rolldown\runtime", "\\"),
		] {
			for (Offset, _) in Text.match_indices(Needle) {
				let Rest = &Text[Offset + Needle.len()..];

				let Digits:String = Rest
					.chars()
					.take_while(|Character| Character.is_ascii_digit())
					.collect();

				if !Rest.starts_with(&format!("{Digits}.js")) {
					continue;
				}

				if !Out
					.join("_virtual")
					.join("_rolldown")
					.join(&format!("runtime{Digits}.js"))
					.is_file()
				{
					let _ = Separator;

					return true;
				}
			}
		}
	}

	false
}

/// Whether a `"type": "module"` package's existing entry is not ESM, for
/// example a CommonJS-converted tree left by an earlier build. Such an entry
/// must be recompiled from its sources rather than counted as ready.
fn Esm_Entry_Stale(Directory:&Path, Relative:&str, Output:&Path) -> bool {
	if !Package_Is_Module(Output) {
		return false;
	}

	let Entry = Directory.join(Relative);

	let Entry = match Entry.is_file() {
		true => Entry,

		false => Directory.join(format!("{}.js", Relative)),
	};

	match Hosted::Scan::File::Text(&Entry) {
		Ok(Text) => !Esm_Syntax::Fn(Text.as_ref()),

		Err(_) => true,
	}
}

async fn CommonJsTree(Out:&Path) -> Result<(usize, bool)> {
	if !Out.is_dir() {
		return Ok((0, false));
	}

	// Upstream `github` is a `"type": "module"` package compiled by `tsc` with
	// `module: NodeNext`: its `out/` tree is ESM on purpose and relies on
	// `import.meta.url`
	// (`createRequire(import.meta.url)('@vscode/internal-github')`). Converting
	// it to CommonJS would erase `import.meta.url` and break the host-provided
	// internal module; Node's ESM loader selects ESM for this package because
	// the extension host checks `extension.type === "module"`.
	if Package_Is_Module(Out) {
		return Ok((0, false));
	}

	// `Out` is relative to the Rest run's working directory (`Paths.Target` is
	// `../Rest/Target/...`). Rolldown resolves every entry relative to `CWD`,
	// so pass it an absolute tree; a relative `CWD` joined with the relative
	// entries repeats the prefix and cannot be resolved.
	let Absolute = std::fs::canonicalize(Out).map_err(|Cause| {
		anyhow::anyhow!("canonicalize {}: {Cause}", Out.display())
	})?;

	// `canonicalize` yields a verbatim (`\\?\`) path on Windows; rolldown's
	// resolver expects an ordinary absolute path. Strip the verbatim marker on
	// the text form: `Path::strip_prefix` compares parsed components, and a
	// `VerbatimDisk` prefix does not equal the `Verbatim` prefix `\\?\`.
	let Absolute = Plain_Path(&Absolute);

	let Out = Absolute.as_path();

	let mut Files = Vec::new();

	CollectJs(Out, &mut Files)?;

	Files.sort();

	// Exclude Rolldown's own ESM runtime helper from the conversion entries.
	// Passing `_virtual/_rolldown/runtime.js` back as an input entry collides
	// with Rolldown's virtual helper name; it then rewrites imports to
	// `runtime2.js` without emitting that file.
	let Entries:Vec<PathBuf> = Files
		.iter()
		.filter(|File| {
			!File
				.strip_prefix(Out)
				.map(|Relative| {
					Relative
						.to_string_lossy()
						.replace('\\', "/")
						.starts_with("_virtual/_rolldown/")
				})
				.unwrap_or(false)
		})
		.cloned()
		.collect();

	let mut Stale = false;

	for File in &Files {
		if Esm_Syntax::Fn(
			Hosted::Scan::File::Text(File)
				.map_err(|Cause| {
					anyhow::anyhow!("read {}: {Cause}", File.display())
				})?
				.as_ref(),
		) {
			Stale = true;

			break;
		}
	}

	if !Stale {
		return Ok((Files.len(), false));
	}

	let Temp = std::env::temp_dir().join(format!(
		"land-ext-cjs-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Temp);

	std::fs::create_dir_all(&Temp)?;

	let Options = crate::Bundler::Options::Struct {
		CWD:Some(Out.to_path_buf()),

		Entries:Entries.clone(),

		EntryNames:Vec::new(),

		OutDir:Some(Temp.clone()),

		OutFile:None,

		Format:Some(rolldown::OutputFormat::Cjs),

		Platform:Some(rolldown::Platform::Node),

		Target:None,

		Minify:false,

		TreeShaking:false,

		// Keep relative JSON requires native: Node's CommonJS loader reads
		// `../package.json` directly, while Rolldown resolves it as an internal
		// module and rewrites the specifier to a `package.json.js` output that
		// is not emitted beside the converted tree.
		External:vec!["*.json".to_string()],

		ExternalBare:true,

		SourceMap:None,

		Alias:Vec::new(),

		EntryFileNames:None,

		Define:Vec::new(),

		ModuleTypes:Vec::new(),

		Banner:None,

		KeepNames:false,

		CodeSplitting:None,

		PreserveModules:true,

		PreserveModulesRoot:Some(Out.to_string_lossy().into_owned()),
	};

	// Rolldown spawns module-loader work onto the Tokio runtime. Run its
	// blocking `futures::executor::block_on` on the blocking pool so the
	// runtime stays free to drive those tasks instead of deadlocking or
	// dropping them when no runtime is active.
	let Bundle_Task = Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::Enum::Background,
		move || crate::Bundler::Run::Fn(Options),
	)
	.await;

	let Outcome = Bundle_Task
		.await
		.map_err(|Cause| {
			anyhow::anyhow!("CommonJS bundler task failed: {Cause}")
		})?;

	if let Err(Cause) = Outcome {
		let _ = std::fs::remove_dir_all(&Temp);

		return Err(anyhow::anyhow!(
			"convert {} to CommonJS: {Cause}",
			Out.display()
		));
	}

	let Copied = CopyJs(&Temp, &Temp, Out)?;

	let _ = std::fs::remove_dir_all(&Temp);

	if Copied == 0 {
		return Err(anyhow::anyhow!(
			"CommonJS conversion of {} emitted no modules",
			Out.display()
		));
	}

	for File in &Files {
		if Esm_Syntax::Fn(
			Hosted::Scan::File::Text(File)
				.map_err(|Cause| {
					anyhow::anyhow!("read {}: {Cause}", File.display())
				})?
				.as_ref(),
		) {
			return Err(anyhow::anyhow!(
				"CommonJS conversion left ESM syntax in {}",
				File.display()
			));
		}
	}

	Ok((Copied, true))
}

/// Whether the nearest package manifest owning `Out` declares
/// `"type": "module"`, making its JavaScript outputs ESM rather than CommonJS.
///
/// `out/` belongs to the extension package; `client/out/` belongs to the
/// nested `client/` package when one exists, otherwise to the extension
/// package. An absent or unreadable manifest keeps the existing CommonJS path.
fn Package_Is_Module(Out:&Path) -> bool {
	let Some(Parent) = Out.parent() else {
		return false;
	};

	for Directory in [Some(Parent), Parent.parent()].into_iter().flatten() {
		let Some(Parsed) = crate::Modules::Manifest::Read_At(Directory) else {
			continue;
		};

		return crate::Modules::Manifest::Text(&Parsed, "type").as_deref()
			== Some("module");
	}

	false
}

/// Converts a canonicalized Windows verbatim path into an ordinary absolute
/// path without changing its meaning.
pub(super) fn Plain_Path(Path:&Path) -> PathBuf {
	let Text = Path.to_string_lossy();

	if let Some(Rest) = Text.strip_prefix(r"\\?\UNC\") {
		return PathBuf::from(format!(r"\\{Rest}"));
	}

	if let Some(Rest) = Text.strip_prefix(r"\\?\") {
		return PathBuf::from(Rest);
	}

	Path.to_path_buf()
}

fn CollectJs(
	Directory:&Path,

	Files:&mut Vec<std::path::PathBuf>,
) -> Result<()> {
	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!("read {}: {Cause}", Directory.display())
	})? {
		let Path = Entry?.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			CollectJs(&Path, Files)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			Files.push(Path);
		}
	}

	Ok(())
}

fn CopyJs(Root:&Path, Directory:&Path, Destination:&Path) -> Result<usize> {
	let mut Count = 0usize;

	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!("read {}: {Cause}", Directory.display())
	})? {
		let Path = Entry?.path();

		if Path.is_dir() {
			Count += CopyJs(Root, &Path, Destination)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			let Target =
				Destination.join(Path.strip_prefix(Root).map_err(|Cause| {
					anyhow::anyhow!("relative path {}: {Cause}", Path.display())
				})?);

			match Hosted::File::CopyChanged::Fn(&Path, &Target) {
				Ok(_) => {},

				Err(Hosted::File::CopyChanged::Fault::Read { Why, .. })
				| Err(Hosted::File::CopyChanged::Fault::Not_Utf8 { Why, .. })
				| Err(Hosted::File::CopyChanged::Fault::Write { Why, .. }) => {
					return Err(anyhow::anyhow!(
						"copy {} to {}: {Why}",
						Path.display(),
						Target.display()
					));
				},
			}

			Count += 1;
		}
	}

	Ok(Count)
}

static NEXT:std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// AST-based detection of stale ESM syntax in an emitted module tree.
mod Esm_Syntax;

/// Content-addressed reuse for per-file extension output trees.
mod Incremental;

#[cfg(test)]
mod Tests;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use anyhow::Result;

use crate::{Compiler::BuildCache::Cache as Rest_Cache, Layout};
use super::Manifest::Roots;
