//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Rest verbs, one variant per command spelling
//!   (`Walk`, `Compile`, `Watch`, `Land`, `Reach`, `Explore`, `Model`, `Fact`,
//!   `History`, `Server`, `Artifact`, `Provider`, `Bundle`, `WorkbenchBundle`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `CLI::Run` modules own the work.
//! - `Watch` carries no `--Parallel` and no `--Exclude`: a watched rebuild
//!   rebuilds the changed file, not a selected set.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

use clap::Subcommand;

/// The default directory the walk starts from.
pub const DefaultRoot:&str = ".";

/// The default suffix an entry must carry.
pub const DefaultPattern:&str = ".ts";

/// The default path fragments the walk skips.
pub const DefaultExclude:&str = "node_modules";

/// The default exclude list a `Compile` run skips.
pub const CompileExclude:&str = "node_modules,.d.ts";

/// The default directory a `Walk` run writes its compiled files under.
pub const DefaultOutput:&str = "Target/Walk";

/// The Rest verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Walk the tree and compile every matching TypeScript source
	#[command(name = "Walk")]
	Walk {
		/// The directory the walk starts from
		#[arg(long = "Root", short = 'R', default_value = crate::CLI::Verb::DefaultRoot)]
		Root:String,

		/// The suffix an entry must carry
		#[arg(long = "Pattern", default_value = crate::CLI::Verb::DefaultPattern)]
		Pattern:String,

		/// Path fragments the walk skips (comma-separated)
		#[arg(
			long = "Exclude",
			short = 'E',
			value_delimiter = ',',
			default_value = crate::CLI::Verb::DefaultExclude
		)]
		Exclude:Vec<String>,

		/// Build the entries in parallel
		#[arg(long = "Parallel", short = 'P')]
		Parallel:bool,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o', default_value = crate::CLI::Verb::DefaultOutput)]
		Output:String,
	},

	/// Compile one selected root
	#[command(name = "Compile")]
	Compile {
		/// Input directory containing TypeScript files
		#[arg(long = "Input", short = 'i')]
		Input:String,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o')]
		Output:String,

		/// ECMAScript target (for example esnext)
		#[arg(long = "Target", default_value = "esnext")]
		Target:String,

		/// Module system (commonjs, esmodule)
		#[arg(long = "Module", default_value = "esmodule")]
		Module:String,

		/// Enable source maps
		#[arg(long = "SourceMaps")]
		SourceMaps:bool,

		/// Use defineForClassFields (VS Code: false)
		#[arg(long = "UseDefineForClassFields")]
		UseDefineForClassFields:bool,

		/// Minify the generated JavaScript
		#[arg(long = "Minify")]
		Minify:bool,

		/// Rename `#private` class members to short names
		#[arg(long = "Mangle")]
		Mangle:bool,

		/// Drop comments from the generated JavaScript
		#[arg(long = "StripComments")]
		StripComments:bool,

		/// Format and provenance-stamp the emitted modules as generated output
		#[arg(long = "Generated")]
		Generated:bool,

		/// Compile in parallel
		#[arg(long = "Parallel", short = 'P')]
		Parallel:bool,

		/// Exclude patterns (comma-separated)
		#[arg(
			long = "Exclude",
			short = 'E',
			value_delimiter = ',',
			default_value = crate::CLI::Verb::CompileExclude
		)]
		Exclude:Vec<String>,

		/// Compile-time global defines (`KEY=VALUE`, repeatable)
		#[arg(long = "Define", value_delimiter = ',')]
		Define:Vec<String>,

		/// File of compile-time defines, one `KEY=VALUE` per line
		#[arg(long = "DefineFile")]
		DefineFile:Option<String>,
	},

	/// Bundle TypeScript/JavaScript entries with Rolldown
	#[command(name = "Bundle")]
	Bundle {
		/// Entry module to bundle
		#[arg(long = "Entry", short = 'e')]
		Entry:String,

		/// Output file
		#[arg(long = "Out", short = 'o')]
		Out:String,

		/// Output format (esm, cjs, iife, umd)
		#[arg(long = "Format", default_value = "esm")]
		Format:String,

		/// Target platform (node, browser, neutral)
		#[arg(long = "Platform", default_value = "node")]
		Platform:String,

		/// Minify the output
		#[arg(long = "Minify")]
		Minify:bool,

		/// Emit a source map
		#[arg(long = "SourceMaps")]
		SourceMaps:bool,

		/// Modules never bundled (`pattern`; `prefix*` wildcard; repeatable)
		#[arg(long = "External")]
		External:Vec<String>,

		/// Compile-time defines (`KEY=VALUE`, repeatable)
		#[arg(long = "Define")]
		Define:Vec<String>,

		/// File of compile-time defines, one `KEY=VALUE` per line
		#[arg(long = "DefineFile")]
		DefineFile:Option<String>,

		/// Alias `specifier=replacement` (repeatable)
		#[arg(long = "Alias")]
		Alias:Vec<String>,

		/// Banner text prepended to the bundle
		#[arg(long = "Banner")]
		Banner:Option<String>,

		/// Keep function names when minifying
		#[arg(long = "KeepNames")]
		KeepNames:bool,
	},

	/// Bundle the compiled workbench for the Rest–Sky bundle protocol
	#[command(name = "WorkbenchBundle")]
	WorkbenchBundle {
		/// Path to a `land.rest.bundle.request.v1` JSON request (or
		/// LAND_REST_BUNDLE_REQUEST when omitted)
		#[arg(long = "Request", short = 'r')]
		Request:Option<String>,

		/// Bundle output directory (defaults to the request's `outDir`)
		#[arg(long = "Out", short = 'o')]
		Out:Option<String>,
	},

	/// Recompile TypeScript sources as they are written; `--Live` watches the
	/// whole Land workspace and reloads the page
	#[command(name = "Watch")]
	Watch {
		/// Directory to watch for TypeScript files (single-root watch mode)
		#[arg(long = "Input", short = 'i')]
		Input:Option<String>,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o')]
		Output:Option<String>,

		/// ECMAScript target (for example esnext)
		#[arg(long = "Target", default_value = "esnext")]
		Target:String,

		/// Module system (commonjs, esmodule)
		#[arg(long = "Module", default_value = "esmodule")]
		Module:String,

		/// Enable source maps
		#[arg(long = "SourceMaps")]
		SourceMaps:bool,

		/// Use defineForClassFields (VS Code: false)
		#[arg(long = "UseDefineForClassFields")]
		UseDefineForClassFields:bool,

		/// Minify the generated JavaScript
		#[arg(long = "Minify")]
		Minify:bool,

		/// Rename `#private` class members to short names
		#[arg(long = "Mangle")]
		Mangle:bool,

		/// Drop comments from the generated JavaScript
		#[arg(long = "StripComments")]
		StripComments:bool,

		/// Format and provenance-stamp the emitted modules as generated output
		#[arg(long = "Generated")]
		Generated:bool,

		/// Watch the whole workspace (Rest, Sky, Wind, Worker, ...), re-run
		/// the affected turbo `prepublishOnly` tasks, recompile Sky and reload
		/// the page
		#[arg(long = "Live")]
		Live:bool,

		/// Port of the live-reload endpoint (default LiveReloadPort or 35729)
		#[arg(long = "Port")]
		Port:Option<u16>,

		/// Sky shell variant the live loop builds (e.g. `Mountain` for the
		/// Tauri app; passed to the turbo `prepublishOnly` env)
		#[arg(long = "Variant")]
		Variant:Option<String>,
	},

	/// Compile Land's own Element TypeScript with this compiler
	#[command(name = "Land")]
	Land,

	/// Report how much of the tree the entries reach
	#[command(name = "Reach")]
	Reach,

	/// Generative exploration of the pinned source: contexts, typed holes,
	/// reach, sequences
	#[command(name = "Explore")]
	Explore,

	/// Re-emit the Element's Model projections from the store (no tree
	/// rebuild)
	#[command(name = "Model")]
	Model,

	/// Derive the source facts (state families, events) into the store (no
	/// tree rebuild)
	#[command(name = "Fact")]
	Fact,

	/// Replay one file's revisions over the pinned Editor's git history
	#[command(name = "History")]
	History {
		/// Repo-relative path to replay (for example
		/// src/vs/code/electron-main/app.ts)
		#[arg(value_name = "Path")]
		Path:String,

		/// JSONL receipt output file (default Target/History/<slug>.jsonl)
		#[arg(long = "Out")]
		Out:Option<String>,

		/// Resumable cursor file (default <Out>.cursor)
		#[arg(long = "Cursor")]
		Cursor:Option<String>,

		/// Editor git checkout (default the pinned Editor layout)
		#[arg(long = "GitRoot")]
		GitRoot:Option<String>,

		/// Print the receipts, timeline and changes as JSON
		#[arg(long = "Json")]
		Json:bool,
	},

	/// Compile the VS Code server tree and place what it runs with
	#[command(name = "Server")]
	Server,

	/// Realise a declared candidate set (tree copies) from a JSON config
	#[command(name = "Artifact")]
	Artifact {
		/// JSON list of candidate objects (omit for the server tree)
		#[arg(long = "Config", short = 'c')]
		Config:Option<String>,
	},

	/// Print the provider-owned build defines as shell exports
	#[command(name = "Provider")]
	Provider,
}
