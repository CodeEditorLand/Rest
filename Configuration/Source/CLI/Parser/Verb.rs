//! # CLI::Parser::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `ParserVerbEnum`: the closed set of Rest verbs, one variant per command
//!   spelling (`Walk`, `Compile`, `Bundle`, `WorkbenchBundle`, `Watch`, `Land`,
//!   `Reach`, `Explore`, `Model`, `Fact`, `History`, `Server`, `Artifact`,
//!   `Provider`, `Completions`).
//! - `MUST` every verb, flag, alias, default and closed value set agree with
//!   `CLI::Parser::Registry`; the registry tests compare the clap command tree
//!   against the typed rows.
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
//! - `CLI::Parser::Registry`'s structural rows remain a deliberate authored
//!   mirror of this clap declaration after task-351 (task-299 class B): runtime
//!   `CommandFactory` rows cannot preserve the registry's public `&'static`
//!   API, closed `Format`/`Platform` value sets or free-form
//!   `Target`/`Module` suggestions, and a macro-generated enum needs a new row
//!   DSL plus regenerated outputs and Cargo verification unavailable here.
//!   Default leaves below project Registry-owned `Default_*` constants; parity
//!   tests own the structural sync.
//! - `Bundle --Format/--Platform` intentionally stay free-form `String` clap
//!   arguments: `CLI::Run::Build::Bundle::Fn` accepts their closed values
//!   case-insensitively with its own errors, preserving parse/help/error bytes.
//!   `Registry::Owner_Validated_Value_Flags::Const` records that explicit exception;
//!   `Validate_Invocation`, completions and parity tests enforce the closed
//!   `Format`/`Platform` sets.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

pub mod CompileExclude;

pub mod DefaultExclude;

pub mod DefaultOutput;

pub mod DefaultPattern;

pub mod DefaultRoot;

/// The Rest verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum ParserVerbEnum {
	/// Walk the tree and compile every matching TypeScript source
	#[command(name = "Walk")]
	Walk {
		/// The directory the walk starts from
		#[arg(long = "Root", short = 'R', default_value = crate::CLI::Parser::Registry::Default_Root::Const, alias = "root")]
		Root: String,

		/// The suffix an entry must carry
		#[arg(long = "Pattern", default_value = crate::CLI::Parser::Registry::Default_Pattern::Const, alias = "pattern")]
		Pattern: String,

		/// Path fragments the walk skips (comma-separated)
		#[arg(
			long = "Exclude",
			short = 'E',
			value_delimiter = ',',
			default_value = crate::CLI::Parser::Registry::Default_Exclude::Const,
			alias = "exclude"
		)]
		Exclude: Vec<String>,

		/// Build the entries in parallel
		#[arg(long = "Parallel", short = 'P', alias = "parallel")]
		Parallel: bool,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o', default_value = crate::CLI::Parser::Registry::Default_Output::Const, alias = "output")]
		Output: String,
	},

	/// Compile one selected root
	#[command(name = "Compile")]
	Compile {
		/// Input directory containing TypeScript files
		#[arg(long = "Input", short = 'i', alias = "input")]
		Input: String,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o', alias = "output")]
		Output: String,

		/// ECMAScript target (for example esnext)
		#[arg(long = "Target", default_value = crate::CLI::Parser::Registry::Default_Target::Const, alias = "target")]
		Target: String,

		/// Module system (commonjs, esmodule)
		#[arg(long = "Module", default_value = crate::CLI::Parser::Registry::Default_Module::Const, alias = "module")]
		Module: String,

		/// Enable source maps
		#[arg(long = "SourceMaps", aliases = ["sourcemaps", "source-maps"])]
		SourceMaps: bool,

		/// Use defineForClassFields (VS Code: false)
		#[arg(long = "UseDefineForClassFields", aliases = ["usedefineforclassfields", "use-define-for-class-fields"])]
		UseDefineForClassFields: bool,

		/// Accept JSX syntax in any file, not only `.tsx`/`.jsx`
		#[arg(long = "JSX", alias = "jsx")]
		JSX: bool,

		/// Minify the generated JavaScript
		#[arg(long = "Minify", alias = "minify")]
		Minify: bool,

		/// Rename `#private` class members to short names
		#[arg(long = "Mangle", alias = "mangle")]
		Mangle: bool,

		/// Drop comments from the generated JavaScript
		#[arg(long = "StripComments", aliases = ["stripcomments", "strip-comments"])]
		StripComments: bool,

		/// Format and provenance-stamp the emitted modules as generated output
		#[arg(long = "Generated", alias = "generated")]
		Generated: bool,

		/// Compile in parallel
		#[arg(long = "Parallel", short = 'P', alias = "parallel")]
		Parallel: bool,

		/// Exclude patterns (comma-separated)
		#[arg(
			long = "Exclude",
			short = 'E',
			value_delimiter = ',',
			default_value = crate::CLI::Parser::Registry::Default_Compile_Exclude::Const,
			alias = "exclude"
		)]
		Exclude: Vec<String>,

		/// Compile-time global defines (`KEY=VALUE`, repeatable)
		#[arg(long = "Define", value_delimiter = ',', alias = "define")]
		Define: Vec<String>,

		/// File of compile-time defines, one `KEY=VALUE` per line
		#[arg(long = "DefineFile", aliases = ["definefile", "define-file"])]
		DefineFile: Option<String>,
	},

	/// Bundle TypeScript/JavaScript entries with Rolldown
	#[command(name = "Bundle")]
	Bundle {
		/// Entry module to bundle
		#[arg(long = "Entry", short = 'e', alias = "entry")]
		Entry: String,

		/// Output file
		#[arg(long = "Out", short = 'o', alias = "out")]
		Out: String,

		/// Output format (esm, cjs, iife, umd)
		#[arg(long = "Format", default_value = crate::CLI::Parser::Registry::Default_Bundle_Format::Const, alias = "format")]
		Format: String,

		/// Target platform (node, browser, neutral)
		#[arg(long = "Platform", default_value = crate::CLI::Parser::Registry::Default_Platform::Const, alias = "platform")]
		Platform: String,

		/// Target environment for the transform (for example esnext, es2015)
		#[arg(long = "Target", default_value = crate::CLI::Parser::Registry::Default_Target::Const, alias = "target")]
		Target: String,

		/// Minify the output
		#[arg(long = "Minify", alias = "minify")]
		Minify: bool,

		/// Emit a source map
		#[arg(long = "SourceMaps", aliases = ["sourcemaps", "source-maps"])]
		SourceMaps: bool,

		/// Modules never bundled (`pattern`; `prefix*` wildcard; repeatable)
		#[arg(long = "External", alias = "external")]
		External: Vec<String>,

		/// Compile-time defines (`KEY=VALUE`, repeatable)
		#[arg(long = "Define", alias = "define")]
		Define: Vec<String>,

		/// File of compile-time defines, one `KEY=VALUE` per line
		#[arg(long = "DefineFile", aliases = ["definefile", "define-file"])]
		DefineFile: Option<String>,

		/// Alias `specifier=replacement` (repeatable)
		#[arg(long = "Alias", alias = "alias")]
		Alias: Vec<String>,

		/// Banner text prepended to the bundle
		#[arg(long = "Banner", alias = "banner")]
		Banner: Option<String>,

		/// Keep function names when minifying
		#[arg(long = "KeepNames", aliases = ["keepnames", "keep-names"])]
		KeepNames: bool,
	},

	/// Bundle the compiled workbench for the Rest–Sky bundle protocol
	#[command(name = "WorkbenchBundle")]
	WorkbenchBundle {
		/// Path to a `land.rest.bundle.request.v1` JSON request (or
		/// LAND_REST_BUNDLE_REQUEST when omitted)
		#[arg(long = "Request", short = 'r', alias = "request")]
		Request: Option<String>,

		/// Bundle output directory (defaults to the request's `outDir`)
		#[arg(long = "Out", short = 'o', alias = "out")]
		Out: Option<String>,
	},

	/// Recompile TypeScript sources as they are written; `--Live` watches the
	/// whole Land workspace and reloads the page
	#[command(name = "Watch")]
	Watch {
		/// Directory to watch for TypeScript files (single-root watch mode)
		#[arg(long = "Input", short = 'i', alias = "input")]
		Input: Option<String>,

		/// Output directory for compiled JavaScript files
		#[arg(long = "Output", short = 'o', alias = "output")]
		Output: Option<String>,

		/// ECMAScript target (for example esnext)
		#[arg(long = "Target", default_value = crate::CLI::Parser::Registry::Default_Target::Const, alias = "target")]
		Target: String,

		/// Module system (commonjs, esmodule)
		#[arg(long = "Module", default_value = crate::CLI::Parser::Registry::Default_Module::Const, alias = "module")]
		Module: String,

		/// Enable source maps
		#[arg(long = "SourceMaps", aliases = ["sourcemaps", "source-maps"])]
		SourceMaps: bool,

		/// Use defineForClassFields (VS Code: false)
		#[arg(long = "UseDefineForClassFields", aliases = ["usedefineforclassfields", "use-define-for-class-fields"])]
		UseDefineForClassFields: bool,

		/// Accept JSX syntax in any file, not only `.tsx`/`.jsx`
		#[arg(long = "JSX", alias = "jsx")]
		JSX: bool,

		/// Minify the generated JavaScript
		#[arg(long = "Minify", alias = "minify")]
		Minify: bool,

		/// Rename `#private` class members to short names
		#[arg(long = "Mangle", alias = "mangle")]
		Mangle: bool,

		/// Drop comments from the generated JavaScript
		#[arg(long = "StripComments", aliases = ["stripcomments", "strip-comments"])]
		StripComments: bool,

		/// Format and provenance-stamp the emitted modules as generated output
		#[arg(long = "Generated", alias = "generated")]
		Generated: bool,

		/// Watch the whole workspace (Rest, Sky, Wind, Worker, ...), re-run
		/// the affected turbo `prepublishOnly` tasks, recompile Sky and reload
		/// the page
		#[arg(long = "Live", alias = "live")]
		Live: bool,

		/// Port of the live-reload endpoint (default LiveReloadPort or 35729)
		#[arg(long = "Port", alias = "port")]
		Port: Option<u16>,

		/// Sky shell variant the live loop builds (e.g. `Mountain` for the
		/// Tauri app; passed to the turbo `prepublishOnly` env)
		#[arg(long = "Variant", alias = "variant")]
		Variant: Option<String>,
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
		Path: String,

		/// JSONL receipt output file (default Target/History/<slug>.jsonl)
		#[arg(long = "Out", alias = "out")]
		Out: Option<String>,

		/// Resumable cursor file (default <Out>.cursor)
		#[arg(long = "Cursor", alias = "cursor")]
		Cursor: Option<String>,

		/// Editor git checkout (default the pinned Editor layout)
		#[arg(long = "GitRoot", aliases = ["gitroot", "git-root"])]
		GitRoot: Option<String>,

		/// Print the receipts, timeline and changes as JSON
		#[arg(long = "JSON", alias = "json")]
		JSON: bool,
	},

	/// Compile the VS Code server tree and place what it runs with
	#[command(name = "Server")]
	Server,

	/// Realise a declared candidate set (tree copies) from a JSON config
	#[command(name = "Artifact")]
	Artifact {
		/// JSON list of candidate objects (omit for the server tree)
		#[arg(long = "Config", short = 'c', alias = "config")]
		Config: Option<String>,
	},

	/// Print the provider-owned build defines as shell exports
	#[command(name = "Provider")]
	Provider,

	/// Print a shell completion script generated from the typed CLI registry
	#[command(name = "Completions")]
	Completions {
		/// The shell the completion script targets (bash, zsh, powershell)
		#[arg(
			long = "Shell",
			default_value = crate::CLI::Parser::Registry::Default_Shell::Const,
			value_parser = clap::builder::PossibleValuesParser::new(["bash", "zsh", "powershell"]),
			alias = "shell"
		)]
		Shell: String,
	},
}

use clap::Subcommand;
