//! # Rest::CLI::Parser::Registry::Verbs: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Verbs` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Every Rest verb in clap help order.
pub fn Fn() -> &'static [Verb] {
	static ROWS: &[Verb] = &[
		Verb {
			Name: Walk,

			Description: "Walk the tree and compile every matching TypeScript source",

			Flags: &[
				Default_To(&Root, Default_Root),
				Default_To(&Pattern, Default_Pattern),
				Default_To(&Exclude, Default_Exclude),
				Optional(&Parallel),
				Default_To(&Output, Default_Output),
			],

			Positionals: &[],
		},
		Verb {
			Name: Compile,

			Description: "Compile one selected root",

			Flags: &[
				Required(&Input),
				Required(&Output),
				Default_To(&Target, Default_Target),
				Default_To(&Module, Default_Module),
				Optional(&SourceMaps),
				Optional(&UseDefineForClassFields),
				Optional(&JSX),
				Optional(&Minify),
				Optional(&Mangle),
				Optional(&StripComments),
				Optional(&Generated),
				Optional(&Parallel),
				Default_To(&Exclude, Default_Compile_Exclude),
				Optional(&Define),
				Optional(&DefineFile),
			],

			Positionals: &[],
		},
		Verb {
			Name: Bundle,

			Description: "Bundle TypeScript/JavaScript entries with Rolldown",

			Flags: &[
				Required(&Entry),
				Required(&Out),
				Default_To(&Format, Default_Bundle_Format),
				Default_To(&Platform, Default_Platform),
				Default_To(&Target, Default_Target),
				Optional(&Minify),
				Optional(&SourceMaps),
				Optional(&External),
				Optional(&Define),
				Optional(&DefineFile),
				Optional(&Alias),
				Optional(&Banner),
				Optional(&KeepNames),
			],

			Positionals: &[],
		},
		Verb {
			Name: WorkbenchBundle,

			Description: "Bundle the compiled workbench for the Rest–Sky bundle protocol",

			Flags: &[Optional(&Request), Optional(&Out)],

			Positionals: &[],
		},
		Verb {
			Name: Watch,

			Description: "Recompile TypeScript sources as they are written",

			Flags: &[
				Optional(&Input),
				Optional(&Output),
				Default_To(&Target, Default_Target),
				Default_To(&Module, Default_Module),
				Optional(&SourceMaps),
				Optional(&UseDefineForClassFields),
				Optional(&JSX),
				Optional(&Minify),
				Optional(&Mangle),
				Optional(&StripComments),
				Optional(&Generated),
				Optional(&Live),
				Optional(&Port),
				Optional(&Variant),
			],

			Positionals: &[],
		},
		Verb {
			Name: Land,

			Description: "Compile Land's own Element TypeScript with this compiler",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Reach,

			Description: "Report how much of the tree the entries reach",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Explore,

			Description: "Generative exploration of the pinned source",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Model,

			Description: "Re-emit the Element's Model projections from the store",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Fact,

			Description: "Derive the source facts into the store",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: History,

			Description: "Replay one file's revisions over the pinned Editor's git history",

			Flags: &[
				Optional(&Out),
				Optional(&Cursor),
				Optional(&GitRoot),
				Optional(&JSON),
			],

			Positionals: &["Path"],
		},
		Verb {
			Name: Server,

			Description: "Compile the VS Code server tree and place what it runs with",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Artifact,

			Description: "Realise a declared candidate set (tree copies) from a JSON config",

			Flags: &[Optional(&Config)],

			Positionals: &[],
		},
		Verb {
			Name: Provider,

			Description: "Print the provider-owned build defines as shell exports",

			Flags: &[],

			Positionals: &[],
		},
		Verb {
			Name: Completions,

			Description: "Print a shell completion script generated from the typed CLI registry",

			Flags: &[Default_To(&Shell, Default_Shell)],

			Positionals: &[],
		},
	];

	ROWS
}


use super::Required::Fn as Required;
use super::Optional::Fn as Optional;
use super::Default_To::Fn as Default_To;
use super::Default_Root::Const as Default_Root;
use super::Default_Pattern::Const as Default_Pattern;
use super::Default_Exclude::Const as Default_Exclude;
use super::Default_Output::Const as Default_Output;
use super::Default_Compile_Exclude::Const as Default_Compile_Exclude;
use super::Default_Target::Const as Default_Target;
use super::Default_Module::Const as Default_Module;
use super::Default_Bundle_Format::Const as Default_Bundle_Format;
use super::Default_Platform::Const as Default_Platform;
use super::Default_Shell::Const as Default_Shell;
use super::Walk::Const as Walk;
use super::Compile::Const as Compile;
use super::Bundle::Const as Bundle;
use super::WorkbenchBundle::Const as WorkbenchBundle;
use super::Watch::Const as Watch;
use super::Land::Const as Land;
use super::Reach::Const as Reach;
use super::Explore::Const as Explore;
use super::Model::Const as Model;
use super::Fact::Const as Fact;
use super::History::Const as History;
use super::Server::Const as Server;
use super::Artifact::Const as Artifact;
use super::Provider::Const as Provider;
use super::Completions::Const as Completions;
use super::Root::Const as Root;
use super::Pattern::Const as Pattern;
use super::Exclude::Const as Exclude;
use super::Parallel::Const as Parallel;
use super::Output::Const as Output;
use super::Input::Const as Input;
use super::Target::Const as Target;
use super::Module::Const as Module;
use super::SourceMaps::Const as SourceMaps;
use super::UseDefineForClassFields::Const as UseDefineForClassFields;
use super::JSX::Const as JSX;
use super::Minify::Const as Minify;
use super::Mangle::Const as Mangle;
use super::StripComments::Const as StripComments;
use super::Generated::Const as Generated;
use super::Define::Const as Define;
use super::DefineFile::Const as DefineFile;
use super::Entry::Const as Entry;
use super::Out::Const as Out;
use super::Format::Const as Format;
use super::Platform::Const as Platform;
use super::External::Const as External;
use super::Alias::Const as Alias;
use super::Banner::Const as Banner;
use super::KeepNames::Const as KeepNames;
use super::Request::Const as Request;
use super::Live::Const as Live;
use super::Port::Const as Port;
use super::Variant::Const as Variant;
use super::Cursor::Const as Cursor;
use super::GitRoot::Const as GitRoot;
use super::JSON::Const as JSON;
use super::Config::Const as Config;
use super::Shell::Const as Shell;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
