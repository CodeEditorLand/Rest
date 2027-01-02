//! # CLI::Parser::Registry: the typed verb and flag registry of the Rest command surface
//!
//! ## Contract
//!
//! - `Flag`: one long flag with its short spelling, aliases, closed value set
//!   (`Values`), completion hints (`Suggestions`) and repeatability.
//! - `Verb_Flag`: one flag as a verb uses it: the flag row plus the verb's
//!   default and whether the flag is required.
//! - `Verb`: one command spelling with its description, flags and positional
//!   argument names.
//! - `Verbs()`: every `CLI::Parser::Verb::ParserVerbEnum` spelling in help
//!   order.
//! - `Find(Name)`, `Flags_Of(Name)`, `Flag_Of(Verb, Name)`: typed lookups.
//! - `Complete(Verb, Prefix)` and `Flag::Complete(Prefix)`: completion
//!   candidates derived from `Values`/`Suggestions`;
//!   `Render_Completions(Shell)` renders a bash, zsh or PowerShell script from
//!   the same rows.
//! - `Validate()`: structural checks (duplicate/empty names, aliases, shorts,
//!   values, defaults accepted by the closed value set, required flags without
//!   defaults).
//!
//! ## Limits
//!
//! - `CLI::Parser::Verb::ParserVerbEnum` and its clap attributes remain the
//!   Rust declaration; the tests compare the clap command tree (verbs, flags,
//!   shorts, aliases, defaults, clap-declared possible values, positionals)
//!   against these rows so a hand edit that diverges fails.
//! - `Owner_Validated_Value_Flags` names the closed-value flags whose clap
//!   arguments intentionally stay free-form (`Bundle --Format/--Platform`):
//!   owning `CLI::Run::Build::Bundle::Fn` accepts spellings
//!   case-insensitively and returns its own unknown-value errors, preserving
//!   parse/help/validation bytes; `Validate_Invocation`, completions and the
//!   parity tests still enforce their closed `Flag.Values`. Every other
//!   closed-value flag must declare matching clap possible values (`Shell`).
//! - Verb runtime validation stays in the owning `CLI::Run` module; `Values`
//!   mirrors the closed set that module refuses and `Suggestions` never rejects
//!   a free-form value.
//! - The structural rows remain a deliberate authored mirror of
//!   `CLI::Parser::Verb::ParserVerbEnum` after task-351 (task-299 class B;
//!   task-337 decision): a `CommandFactory` projection cannot reproduce the
//!   public `&'static` API, the Registry-only closed `Format`/`Platform` value
//!   sets, free-form `Target`/`Module` suggestions, exact descriptions and row
//!   order without runtime clap introspection; a macro-generated clap enum
//!   needs a new row DSL plus regenerated completion/prepublish artifacts and
//!   Rest/Cargo verification unavailable in this static-only lane. Minimal
//!   owner-backed projection: every default value is declared once by the
//!   `Default_*` constants below, and the `Verb::Default*` leaves plus clap
//!   `default_value` attributes project them; parity tests own structural sync.
//!
//! Because: flags, defaults, aliases and completion candidates used to live
//! only inside clap attributes and shell scripts; one typed table is the
//! source scripts, tests and completion scripts read.

/// One long flag of the Rest command surface.
pub struct Flag {
	/// The long spelling without the leading `--`.
	pub Name: &'static str,

	/// The single-letter spelling, when the flag declares one.
	pub Short: Option<char>,

	/// Every lower-case alias the flag accepts.
	pub Aliases: &'static [&'static str],

	/// The closed set of accepted values; empty when the flag takes a
	/// free-form value.
	pub Values: &'static [&'static str],

	/// Completion candidates for a free-form flag; never used to reject.
	pub Suggestions: &'static [&'static str],

	/// Whether the flag may be repeated.
	pub Multiple: bool,
}

impl Flag {
	/// Whether `Value` is accepted by the flag's closed set (case-insensitive
	/// like the verb's own validation). A free-form flag accepts every value.
	pub fn Accepts(&self, Value: &str) -> bool {
		match self.Values.is_empty() {
			true => true,

			false => {
				self.Values.iter().any(|Each| Each.eq_ignore_ascii_case(Value))
			},
		}
	}

	/// Completion candidates for `Prefix`, in row order, without duplicates.
	pub fn Complete(&self, Prefix: &str) -> Vec<&'static str> {
		let mut Buffer: Vec<&'static str> = Vec::new();

		for Candidate in self.Values.iter().chain(self.Suggestions.iter()) {
			if Candidate.starts_with(Prefix) && !Buffer.contains(Candidate) {
				Buffer.push(*Candidate);
			}
		}

		Buffer
	}
}

/// One flag as one verb uses it.
pub struct Verb_Flag {
	/// The shared flag row.
	pub Flag: &'static Flag,

	/// The clap default for this verb, when the flag declares one.
	pub Default: Option<&'static str>,

	/// Whether clap requires the flag for this verb.
	pub Required: bool,
}

/// One Rest verb.
pub struct Verb {
	/// The command spelling.
	pub Name: &'static str,

	/// The one-line help description.
	pub Description: &'static str,

	/// Every long flag the verb declares.
	pub Flags: &'static [Verb_Flag],

	/// The positional argument names, in declaration order.
	pub Positionals: &'static [&'static str],
}

const fn Required(Flag: &'static Flag) -> Verb_Flag {
	Verb_Flag { Flag, Default: None, Required: true }
}

const fn Optional(Flag: &'static Flag) -> Verb_Flag {
	Verb_Flag { Flag, Default: None, Required: false }
}

const fn Default_To(Flag: &'static Flag, Default: &'static str) -> Verb_Flag {
	Verb_Flag { Flag, Default: Some(Default), Required: false }
}

/// The default `Walk --Root` value.
pub const Default_Root: &str = ".";

/// The default `Walk --Pattern` value.
pub const Default_Pattern: &str = ".ts";

/// The default `Walk --Exclude` value.
pub const Default_Exclude: &str = "node_modules";

/// The default `Walk --Output` value.
pub const Default_Output: &str = "Target/Walk";

/// The default `Compile --Exclude` value.
pub const Default_Compile_Exclude: &str = "node_modules,.d.ts";

/// The default `--Target` value.
pub const Default_Target: &str = "esnext";

/// The default `--Module` value.
pub const Default_Module: &str = "esmodule";

/// The default `Bundle --Format` value.
pub const Default_Bundle_Format: &str = "esm";

/// The default `Bundle --Platform` value.
pub const Default_Platform: &str = "node";

/// The default `Completions --Shell` value.
pub const Default_Shell: &str = "bash";

/// Closed-value flags whose clap arguments intentionally stay free-form.
///
/// `Bundle --Format/--Platform` are validated case-insensitively by
/// `CLI::Run::Build::Bundle::Fn` (which returns its own unknown-value errors);
/// keeping them free-form preserves parse/help/error bytes while
/// `Validate_Invocation`, completions and the registry tests still enforce
/// their closed `Flag.Values`. All other closed-value flags must declare
/// matching clap possible values.
pub const Owner_Validated_Value_Flags: &[(&str, &str)] =
	&[("Bundle", "Format"), ("Bundle", "Platform")];

/// The `--Root` flag.
pub static Root: Flag = Flag {
	Name: "Root",

	Short: Some('R'),

	Aliases: &["root"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Pattern` flag.
pub static Pattern: Flag = Flag {
	Name: "Pattern",

	Short: None,

	Aliases: &["pattern"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Exclude` flag.
pub static Exclude: Flag = Flag {
	Name: "Exclude",

	Short: Some('E'),

	Aliases: &["exclude"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};

/// The `--Parallel` flag.
pub static Parallel: Flag = Flag {
	Name: "Parallel",

	Short: Some('P'),

	Aliases: &["parallel"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Output` flag.
pub static Output: Flag = Flag {
	Name: "Output",

	Short: Some('o'),

	Aliases: &["output"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Input` flag.
pub static Input: Flag = Flag {
	Name: "Input",

	Short: Some('i'),

	Aliases: &["input"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Target` flag.
pub static Target: Flag = Flag {
	Name: "Target",

	Short: None,

	Aliases: &["target"],

	Values: &[],

	Suggestions: &[
		"esnext", "es2022", "es2021", "es2020", "es2019", "es2018", "es2017",
		"es2016", "es2015",
	],

	Multiple: false,
};

/// The `--Module` flag.
pub static Module: Flag = Flag {
	Name: "Module",

	Short: None,

	Aliases: &["module"],

	Values: &[],

	Suggestions: &[
		"esmodule", "esm", "esnext", "es", "nodenext", "node16", "node18",
		"node20", "commonjs", "amd", "umd", "none",
	],

	Multiple: false,
};

/// The `--SourceMaps` flag.
pub static SourceMaps: Flag = Flag {
	Name: "SourceMaps",

	Short: None,

	Aliases: &["sourcemaps", "source-maps"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--UseDefineForClassFields` flag.
pub static UseDefineForClassFields: Flag = Flag {
	Name: "UseDefineForClassFields",

	Short: None,

	Aliases: &["usedefineforclassfields", "use-define-for-class-fields"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--JSX` flag.
pub static JSX: Flag = Flag {
	Name: "JSX",

	Short: None,

	Aliases: &["jsx"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Minify` flag.
pub static Minify: Flag = Flag {
	Name: "Minify",

	Short: None,

	Aliases: &["minify"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Mangle` flag.
pub static Mangle: Flag = Flag {
	Name: "Mangle",

	Short: None,

	Aliases: &["mangle"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--StripComments` flag.
pub static StripComments: Flag = Flag {
	Name: "StripComments",

	Short: None,

	Aliases: &["stripcomments", "strip-comments"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Generated` flag.
pub static Generated: Flag = Flag {
	Name: "Generated",

	Short: None,

	Aliases: &["generated"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Define` flag.
pub static Define: Flag = Flag {
	Name: "Define",

	Short: None,

	Aliases: &["define"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};

/// The `--DefineFile` flag.
pub static DefineFile: Flag = Flag {
	Name: "DefineFile",

	Short: None,

	Aliases: &["definefile", "define-file"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Entry` flag.
pub static Entry: Flag = Flag {
	Name: "Entry",

	Short: Some('e'),

	Aliases: &["entry"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Out` flag.
pub static Out: Flag = Flag {
	Name: "Out",

	Short: Some('o'),

	Aliases: &["out"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Format` flag.
pub static Format: Flag = Flag {
	Name: "Format",

	Short: None,

	Aliases: &["format"],

	Values: &["esm", "esmodule", "cjs", "commonjs", "iife", "umd"],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Platform` flag.
pub static Platform: Flag = Flag {
	Name: "Platform",

	Short: None,

	Aliases: &["platform"],

	Values: &["node", "browser", "neutral"],

	Suggestions: &[],

	Multiple: false,
};

/// The `--External` flag.
pub static External: Flag = Flag {
	Name: "External",

	Short: None,

	Aliases: &["external"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};

/// The `--Alias` flag.
pub static Alias: Flag = Flag {
	Name: "Alias",

	Short: None,

	Aliases: &["alias"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};

/// The `--Banner` flag.
pub static Banner: Flag = Flag {
	Name: "Banner",

	Short: None,

	Aliases: &["banner"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--KeepNames` flag.
pub static KeepNames: Flag = Flag {
	Name: "KeepNames",

	Short: None,

	Aliases: &["keepnames", "keep-names"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Request` flag.
pub static Request: Flag = Flag {
	Name: "Request",

	Short: Some('r'),

	Aliases: &["request"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Live` flag.
pub static Live: Flag = Flag {
	Name: "Live",

	Short: None,

	Aliases: &["live"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Port` flag.
pub static Port: Flag = Flag {
	Name: "Port",

	Short: None,

	Aliases: &["port"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Variant` flag.
pub static Variant: Flag = Flag {
	Name: "Variant",

	Short: None,

	Aliases: &["variant"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Cursor` flag.
pub static Cursor: Flag = Flag {
	Name: "Cursor",

	Short: None,

	Aliases: &["cursor"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--GitRoot` flag.
pub static GitRoot: Flag = Flag {
	Name: "GitRoot",

	Short: None,

	Aliases: &["gitroot", "git-root"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--JSON` flag.
pub static JSON: Flag = Flag {
	Name: "JSON",

	Short: None,

	Aliases: &["json"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Config` flag.
pub static Config: Flag = Flag {
	Name: "Config",

	Short: Some('c'),

	Aliases: &["config"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};

/// The `--Shell` flag.
pub static Shell: Flag = Flag {
	Name: "Shell",

	Short: None,

	Aliases: &["shell"],

	Values: &["bash", "zsh", "powershell"],

	Suggestions: &[],

	Multiple: false,
};

/// The `Walk` verb spelling.
pub const Walk: &str = "Walk";

/// The `Compile` verb spelling.
pub const Compile: &str = "Compile";

/// The `Bundle` verb spelling.
pub const Bundle: &str = "Bundle";

/// The `WorkbenchBundle` verb spelling.
pub const WorkbenchBundle: &str = "WorkbenchBundle";

/// The `Watch` verb spelling.
pub const Watch: &str = "Watch";

/// The `Land` verb spelling.
pub const Land: &str = "Land";

/// The `Reach` verb spelling.
pub const Reach: &str = "Reach";

/// The `Explore` verb spelling.
pub const Explore: &str = "Explore";

/// The `Model` verb spelling.
pub const Model: &str = "Model";

/// The `Fact` verb spelling.
pub const Fact: &str = "Fact";

/// The `History` verb spelling.
pub const History: &str = "History";

/// The `Server` verb spelling.
pub const Server: &str = "Server";

/// The `Artifact` verb spelling.
pub const Artifact: &str = "Artifact";

/// The `Provider` verb spelling.
pub const Provider: &str = "Provider";

/// The `Completions` verb spelling.
pub const Completions: &str = "Completions";

/// Every Rest verb in clap help order.
pub fn Verbs() -> &'static [Verb] {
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

/// Look up one verb by its command spelling.
pub fn Find(Name: &str) -> Option<&'static Verb> {
	Verbs().iter().find(|Each| Each.Name == Name)
}

/// Every flag of one verb, or `None` when the verb is not registered.
pub fn Flags_Of(Name: &str) -> Option<&'static [Verb_Flag]> {
	Find(Name).map(|Each| Each.Flags)
}

/// One flag of one verb, or `None` when either is not registered.
pub fn Flag_Of(Verb: &str, Name: &str) -> Option<&'static Verb_Flag> {
	Flags_Of(Verb)?.iter().find(|Each| Each.Flag.Name == Name)
}

/// Every registered Rest verb spelling.
#[must_use]
pub fn Verb_Names() -> Vec<&'static str> {
	Verbs().iter().map(|Each| Each.Name).collect()
}

/// Every registered long flag name of one verb.
#[must_use]
pub fn Flag_Names(Verb_Name: &str) -> Option<Vec<&'static str>> {
	Flags_Of(Verb_Name)
		.map(|Flags| Flags.iter().map(|Each| Each.Flag.Name).collect())
}

/// Every registered `Compile` flag name.
#[must_use]
pub fn Compile_Flag_Names() -> Vec<&'static str> {
	Flag_Names(Compile).unwrap_or_default()
}

/// Projects one typed Rest invocation from the registry; refuses an unknown
/// verb, an unregistered flag, a rejected closed value or a missing required
/// flag.
pub fn Command(
	Verb_Name: &str,

	Arguments: &[(&str, Option<&str>)],
) -> Result<Vec<String>, String> {
	let Verb = Find(Verb_Name)
		.ok_or_else(|| format!("unknown Rest verb `{Verb_Name}`"))?;

	let mut Seen: Vec<&str> = Vec::new();

	let mut Out_Values: Vec<String> =
		Vec::with_capacity(1 + Arguments.len() * 2);

	Out_Values.push(Verb.Name.to_string());

	for &(Flag_Name, Value) in Arguments {
		let Flag = Flag_Of(Verb_Name, Flag_Name).ok_or_else(|| {
			format!(
				"unregistered Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
			)
		})?;

		if Seen.contains(&Flag_Name) && !Flag.Flag.Multiple {
			return Err(format!(
				"Rest flag `--{Flag_Name}` for verb `{Verb_Name}` is not repeatable"
			));
		}

		if !Seen.contains(&Flag_Name) {
			Seen.push(Flag_Name);
		}

		Out_Values.push(format!("--{Flag_Name}"));

		if let Some(Value) = Value {
			if !Flag.Flag.Accepts(Value) {
				return Err(format!(
					"value `{Value}` is not accepted by Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
				));
			}

			Out_Values.push(Value.to_string());
		}
	}

	for Each in Verb.Flags {
		if Each.Required && !Seen.contains(&Each.Flag.Name) {
			return Err(format!(
				"missing required Rest flag `--{}` for verb `{Verb_Name}`",
				Each.Flag.Name
			));
		}
	}

	Ok(Out_Values)
}

/// Validates a parsed Rest invocation token list against the registry:
/// registered verb, registered flags, closed values and required flags.
pub fn Validate_Invocation(
	Verb_Name: &str,

	Arguments: &[&str],
) -> Result<(), String> {
	let Verb = Find(Verb_Name)
		.ok_or_else(|| format!("unknown Rest verb `{Verb_Name}`"))?;

	let mut Seen: Vec<&str> = Vec::new();

	let mut Index = 0usize;

	while Index < Arguments.len() {
		let Token = Arguments[Index];

		if !Token.starts_with("--") {
			return Err(format!(
				"unexpected Rest argument `{Token}` for verb `{Verb_Name}`"
			));
		}

		let Body = &Token[2..];

		let (Flag_Name, Inline_Value) = match Body.split_once('=') {
			Some((Name, Value)) => (Name, Some(Value)),

			None => (Body, None),
		};

		let Flag = Flag_Of(Verb_Name, Flag_Name).ok_or_else(|| {
			format!(
				"unregistered Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
			)
		})?;

		if Seen.contains(&Flag_Name) && !Flag.Flag.Multiple {
			return Err(format!(
				"Rest flag `--{Flag_Name}` for verb `{Verb_Name}` is not repeatable"
			));
		}

		Seen.push(Flag_Name);

		let mut Value = Inline_Value;

		if Value.is_none() {
			if let Some(Next) = Arguments.get(Index + 1) {
				if !Next.starts_with("--") {
					Value = Some(*Next);

					Index += 1;
				}
			}
		}

		if let Some(Value) = Value {
			if !Flag.Flag.Values.is_empty() && !Flag.Flag.Accepts(Value) {
				return Err(format!(
					"value `{Value}` is not accepted by Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
				));
			}
		}

		Index += 1;
	}

	for Each in Verb.Flags {
		if Each.Required && !Seen.contains(&Each.Flag.Name) {
			return Err(format!(
				"missing required Rest flag `--{}` for verb `{Verb_Name}`",
				Each.Flag.Name
			));
		}
	}

	Ok(())
}

/// Projects the canonical `Rest Compile` invocation for one input/output pair.
pub fn Compile_Command(
	Input_Path: &str,

	Output_Path: &str,
) -> Result<Vec<String>, String> {
	Command(
		Compile,
		&[
			(Input.Name, Some(Input_Path)),
			(Output.Name, Some(Output_Path)),
			(Parallel.Name, None),
		],
	)
}

/// Projects one shell command line for `Rest Compile` from the registry rows.
pub fn Compile_Script_Command(
	Input_Path: &str,

	Output_Path: &str,
) -> Result<String, String> {
	let Args = Compile_Command(Input_Path, Output_Path)?;

	Ok(format!("\"$Rest\" {}", Args.join(" ")))
}

/// Renders `Element/Rest/Configuration/Source/prepublishOnly.sh` from the
/// registry rows.
pub fn Render_Prepublish_Script() -> Result<String, String> {
	let NPM = Compile_Script_Command("Configuration/Source/NPM", "Target/NPM")?;

	let Bin = Compile_Script_Command("Configuration/Source/Bin", "Target/Bin")?;

	let mut Script = String::new();

	Script.push_str(r#"#!/usr/bin/env bash

# Compile this package's TypeScript into Target/ with Rest.
# Generated from Rest CLI::Parser::Registry::Render_Prepublish_Script; edit the registry, not this script.
#
# Like the other Elements' prepublishOnly scripts, this one knows only about
# TypeScript and the compiler that produces it: no cargo, no Rust. Building the
# binary is a separate step, and a script that silently ran 'cargo build' would
# be a Rust script wearing a TypeScript name.
#
# The binary is taken from REST_BINARY_PATH when set, then from 'Rest' on PATH,
# then from the workspace target directory - a developer, a published package
# and CI respectively have one of those.
#
# This script requires @codeeditorland/common to be built (Target/Generated must
# exist) because the compiled TypeScript imports from it. If Common is not yet
# built (e.g., during initial 'pnpm install'), compilation is skipped with a
# warning. Run the build manually after Common is available.

set -eu

Rest="${REST_BINARY_PATH:-}"

if [ -z "$Rest" ]; then
	# Prefer the workspace target binary before PATH: inside a pnpm script
	# 'Rest' on PATH is the node_modules/.bin shim pointing at
	# Target/Bin/Rest.js, which is exactly what this script is about to
	# produce - picking it up first fails with MODULE_NOT_FOUND on a fresh
	# checkout (or after 'cargo clean').
	if [ -x ../../Target/debug/Rest ]; then
		Rest="../../Target/debug/Rest"
	elif [ -x ../../Target/release/Rest ]; then
		Rest="../../Target/release/Rest"
	elif command -v Rest >/dev/null 2>&1; then
		Rest="Rest"
	fi
fi

if [ -z "$Rest" ]; then
	printf '[Rest] No compiler found.\n' >&2
	printf '[Rest] Set REST_BINARY_PATH, put Rest on PATH, or build it first.\n' >&2
	exit 1
fi

# Check if @codeeditorland/common has been built (Target/Generated exists).
# The compiled Rest.ts imports from @codeeditorland/common/Generated/EnvironmentRegistry/Rest.js
CommonGenerated="../../../Common/Target/Generated/EnvironmentRegistry/Rest.js"
if [ ! -f "$CommonGenerated" ]; then
	printf "[Rest] Skipping compilation: @codeeditorland/common not built yet (missing %s).\n" "$CommonGenerated" >&2
	printf "[Rest] Build Common first (cd ../Common && sh Source/prepublishOnly.sh) or run cargo build -p Rest.\n" >&2
	exit 0
fi

printf "[Rest] Compiling Source/NPM with %s\n" "$Rest"

"#);
	Script.push_str(&NPM);

	Script.push_str("\n\n");

	Script.push_str(&Bin);

	Script.push_str(r#"

# A compiler emits content, not permissions. The CLI wrapper is a program, so the
# executable bit is set here rather than assumed from the output.
chmod +x Target/Bin/Rest.js
"#);
	Ok(Script)
}

/// Completion candidates for one verb's flag prefix, in registry order.
pub fn Complete(Verb: &str, Prefix: &str) -> Vec<String> {
	let mut Buffer: Vec<String> = Vec::new();

	for Each in Flags_Of(Verb).unwrap_or(&[]) {
		let Candidate = format!("--{}", Each.Flag.Name);

		if Candidate.starts_with(Prefix) && !Buffer.contains(&Candidate) {
			Buffer.push(Candidate);
		}
	}

	Buffer
}

/// Structural findings of the registry; empty when every row is valid.
pub fn Validate() -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let mut Seen_Verbs: Vec<&str> = Vec::new();

	for Verb in Verbs() {
		if Verb.Name.is_empty() {
			Findings.push(String::from("verb with empty name"));

			continue;
		}

		if Seen_Verbs.contains(&Verb.Name) {
			Findings.push(format!("duplicate verb `{}`", Verb.Name));
		}

		Seen_Verbs.push(Verb.Name);

		if Verb.Description.is_empty() {
			Findings.push(format!("verb `{}` has no description", Verb.Name));
		}

		let mut Seen_Flags: Vec<&str> = Vec::new();

		let mut Seen_Shorts: Vec<char> = Vec::new();

		for Each in Verb.Flags {
			let Flag = Each.Flag;

			if Flag.Name.is_empty() {
				Findings.push(format!(
					"verb `{}` has a flag with an empty name",
					Verb.Name
				));

				continue;
			}

			if Seen_Flags.contains(&Flag.Name) {
				Findings.push(format!(
					"verb `{}` repeats flag `--{}`",
					Verb.Name, Flag.Name
				));
			}

			Seen_Flags.push(Flag.Name);

			if let Some(Short) = Flag.Short {
				if Seen_Shorts.contains(&Short) {
					Findings.push(format!(
						"verb `{}` repeats short `-{Short}`",
						Verb.Name
					));
				}

				Seen_Shorts.push(Short);
			}

			for Alias_Name in Flag.Aliases {
				if Alias_Name.is_empty()
					|| Alias_Name == &Flag.Name
					|| Seen_Flags.contains(Alias_Name)
				{
					Findings.push(format!(
						"verb `{}` flag `--{}` has invalid alias `{Alias_Name}`",
						Verb.Name, Flag.Name
					));
				}
			}

			for (Index, Value) in Flag.Values.iter().enumerate() {
				if Value.is_empty() {
					Findings.push(format!(
						"verb `{}` flag `--{}` has an empty value",
						Verb.Name, Flag.Name
					));
				}

				if Flag.Values[..Index].contains(Value) {
					Findings.push(format!(
						"verb `{}` flag `--{}` repeats value `{Value}`",
						Verb.Name, Flag.Name
					));
				}
			}

			if let Some(Default) = Each.Default {
				if !Flag.Accepts(Default) {
					Findings.push(format!(
						"verb `{}` flag `--{}` default `{Default}` is not \
						 an accepted value",
						Verb.Name, Flag.Name
					));
				}
			}

			if Each.Required && Each.Default.is_some() {
				Findings.push(format!(
					"verb `{}` flag `--{}` is required but declares a default",
					Verb.Name, Flag.Name
				));
			}
		}

		for Positional in Verb.Positionals {
			if Positional.is_empty() {
				Findings.push(format!(
					"verb `{}` has an empty positional name",
					Verb.Name
				));
			}
		}
	}

	Findings
}

/// Render the shell completion script for `Shell` from the registry rows.
///
/// # Errors
///
/// Returns a message naming the supported shells when `Shell` is not one of
/// `bash`, `zsh` or `powershell`.
pub fn Render_Completions(Shell_Name: &str) -> Result<String, String> {
	match Shell_Name.to_ascii_lowercase().as_str() {
		"bash" => Ok(Bash()),

		"zsh" => Ok(Zsh()),

		"powershell" => Ok(PowerShell()),

		Other => {
			Err(format!(
				"unknown completion shell `{Other}` (bash, zsh, powershell)"
			))
		},
	}
}

/// The verb spellings in one space-separated word list.
fn Verb_Words() -> String {
	let mut Words = String::new();

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Words, " ");
		}

		let _ = write!(Words, "{}", Each.Name);
	}

	Words
}

/// One verb's long flag spellings in one space-separated word list.
fn Flag_Words(Verb: &Verb) -> String {
	let mut Words = String::new();

	for (Index, Each) in Verb.Flags.iter().enumerate() {
		if Index > 0 {
			let _ = write!(Words, " ");
		}

		let _ = write!(Words, "--{}", Each.Flag.Name);
	}

	Words
}

/// The bash completion script.
fn Bash() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("# Generated from CLI::Parser::Registry by `Rest Completions --Shell bash`.\n");

	Buffer.push_str("_Rest_complete() {\n");

	Buffer.push_str("\tlocal cur prev verb flags\n");

	Buffer.push_str("\tcur=\"${COMP_WORDS[COMP_CWORD]}\"\n");

	Buffer.push_str("\tif [ \"$COMP_CWORD\" -eq 1 ]; then\n");

	let _ = write!(
		Buffer,
		"\t\tCOMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") )\n",
		Verb_Words()
	);

	Buffer.push_str("\t\treturn 0\n");

	Buffer.push_str("\tfi\n");

	Buffer.push_str("\tverb=\"${COMP_WORDS[1]}\"\n");

	Buffer.push_str("\tprev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n");

	Buffer.push_str("\tcase \"$verb\" in\n");

	for Verb in Verbs() {
		let _ = write!(
			Buffer,
			"\t\t{}) flags=\"{}\" ;;\n",
			Verb.Name,
			Flag_Words(Verb)
		);
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tcase \"$verb:$prev\" in\n");

	for Verb in Verbs() {
		for Each in Verb.Flags {
			if Each.Flag.Values.is_empty() {
				continue;
			}

			let _ = write!(
				Buffer,
				"\t\t{}:--{}) COMPREPLY=( $(compgen -W \"",
				Verb.Name, Each.Flag.Name
			);

			for (Index, Value) in Each.Flag.Values.iter().enumerate() {
				if Index > 0 {
					let _ = write!(Buffer, " ");
				}

				let _ = write!(Buffer, "{Value}");
			}

			let _ = write!(Buffer, "\" -- \"$cur\") ); return 0 ;;\n");
		}
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tCOMPREPLY=( $(compgen -W \"$flags\" -- \"$cur\") )\n");

	Buffer.push_str("}\n");

	Buffer.push_str("complete -F _Rest_complete Rest\n");

	Buffer
}

/// The zsh completion script.
fn Zsh() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("#compdef Rest\n");

	Buffer.push_str(
		"# Generated from CLI::Parser::Registry by `Rest Completions --Shell zsh`.\n",
	);

	Buffer.push_str("_Rest() {\n");

	Buffer.push_str("\tlocal -a verbs flags\n");

	let _ = write!(Buffer, "\tverbs=(");

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Buffer, " ");
		}

		let _ = write!(Buffer, "{}", Each.Name);
	}

	let _ = write!(Buffer, ")\n");

	Buffer.push_str("\tif (( CURRENT == 2 )); then\n");

	Buffer.push_str("\t\t_describe 'verb' verbs\n");

	Buffer.push_str("\t\treturn\n");

	Buffer.push_str("\tfi\n");

	Buffer.push_str("\tlocal verb=$words[2]\n");

	Buffer.push_str("\tcase $verb in\n");

	for Verb in Verbs() {
		let _ = write!(
			Buffer,
			"\t\t{}) flags=({}) ;;\n",
			Verb.Name,
			Flag_Words(Verb)
		);
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tcase \"$verb:$words[CURRENT-1]\" in\n");

	for Verb in Verbs() {
		for Each in Verb.Flags {
			if Each.Flag.Values.is_empty() {
				continue;
			}

			let _ = write!(
				Buffer,
				"\t\t{}:--{}) _values '{}' ",
				Verb.Name,
				Each.Flag.Name,
				Each.Flag.Name.to_ascii_lowercase()
			);

			for (Index, Value) in Each.Flag.Values.iter().enumerate() {
				if Index > 0 {
					let _ = write!(Buffer, " ");
				}

				let _ = write!(Buffer, "{Value}");
			}

			let _ = write!(Buffer, " ;;\n");
		}
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\t_describe 'flag' flags\n");

	Buffer.push_str("}\n");

	Buffer.push_str("compdef _Rest Rest\n");

	Buffer
}

/// The PowerShell completion script.
fn PowerShell() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("# Generated from CLI::Parser::Registry by `Rest Completions --Shell powershell`.\n");

	Buffer.push_str(
		"Register-ArgumentCompleter -Native -CommandName Rest -ScriptBlock {\n",
	);

	Buffer.push_str("\tparam($wordToComplete, $commandAst, $cursorPosition)\n");

	Buffer.push_str("\t$tokens = @($commandAst.CommandElements | ForEach-Object { $_.Extent.Text })\n");

	Buffer.push_str("\tif ($tokens.Count -le 2) {\n");

	let _ = write!(Buffer, "\t\t$candidates = @(");

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Buffer, ", ");
		}

		let _ = write!(Buffer, "'{}'", Each.Name);
	}

	let _ = write!(Buffer, ")\n");

	Buffer.push_str("\t} else {\n");

	Buffer.push_str("\t\t$verb = $tokens[1]\n");

	Buffer.push_str("\t\tswitch ($verb) {\n");

	for Verb in Verbs() {
		let _ = write!(Buffer, "\t\t\t'{}' {{ $candidates = @(", Verb.Name);

		for (Index, Each) in Verb.Flags.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Buffer, ", ");
			}

			let _ = write!(Buffer, "'--{}'", Each.Flag.Name);
		}

		let _ = write!(Buffer, ") }}\n");
	}

	Buffer.push_str("\t\t\tdefault { $candidates = @() }\n");

	Buffer.push_str("\t\t}\n");

	Buffer.push_str("\t}\n");

	Buffer.push_str("\t$candidates | Where-Object { $_ -like \"$wordToComplete*\" } | ForEach-Object {\n");

	Buffer.push_str("\t\t[System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n");

	Buffer.push_str("\t}\n");

	Buffer.push_str("}\n");

	Buffer
}

#[cfg(test)]
mod Tests {
	use bbtree::unsync::BBTreeSet;
	use clap::CommandFactory;

	use super::*;

	/// The registry rows are structurally valid and every default is accepted
	/// by its flag's closed value set.
	#[test]
	fn Registry_Is_Valid() {
		let Findings = Validate();

		assert!(Findings.is_empty(), "registry findings: {Findings:?}");
	}

	/// The clap command tree and the typed rows agree on verbs, flags, shorts,
	/// aliases, defaults, possible values and positionals.
	#[test]
	fn CLI_Matches_Registry() {
		let Command = crate::CLI::Parser::Root::ParserRootRow::command();

		let Clap_Verbs: BBTreeSet<String> = Command
			.get_subcommands()
			.map(|Each| Each.get_name().to_string())
			.filter(|Each| Each != "help")
			.collect();

		let Row_Verbs: BBTreeSet<String> =
			Verbs().iter().map(|Each| Each.Name.to_string()).collect();

		assert_eq!(
			Clap_Verbs, Row_Verbs,
			"clap verbs and registry verbs differ"
		);

		for Verb in Verbs() {
			let Sub = Command
				.get_subcommands()
				.find(|Each| Each.get_name() == Verb.Name)
				.unwrap_or_else(|| panic!("missing clap verb {}", Verb.Name));

			let Args: Vec<&clap::Arg> = Sub
				.get_arguments()
				.filter(|Each| {
					!matches!(Each.get_long(), Some("help" | "version"))
				})
				.collect();

			let Clap_Flags: BBTreeSet<String> = Args
				.iter()
				.filter_map(|Each| Each.get_long())
				.map(str::to_string)
				.collect();

			let Row_Flags: BBTreeSet<String> = Verb
				.Flags
				.iter()
				.map(|Each| Each.Flag.Name.to_string())
				.collect();

			assert_eq!(
				Clap_Flags, Row_Flags,
				"{}: clap flags and registry flags differ",
				Verb.Name
			);

			for Each in Verb.Flags {
				let Arg = Args
					.iter()
					.find(|Arg| Arg.get_long() == Some(Each.Flag.Name))
					.unwrap_or_else(|| {
						panic!("{}: missing --{}", Verb.Name, Each.Flag.Name)
					});

				assert_eq!(
					Arg.get_short(),
					Each.Flag.Short,
					"{} --{} short",
					Verb.Name,
					Each.Flag.Name
				);

				let mut Aliases: Vec<&str> =
					Arg.get_all_aliases().unwrap_or_default();

				Aliases.sort_unstable();

				let mut Expected: Vec<&str> = Each.Flag.Aliases.to_vec();

				Expected.sort_unstable();

				assert_eq!(
					Aliases, Expected,
					"{} --{} aliases",
					Verb.Name, Each.Flag.Name
				);

				let Defaults: Vec<String> = Arg
					.get_default_values()
					.iter()
					.map(|Each| Each.to_string_lossy().into_owned())
					.collect();

				match Each.Default {
					Some(Default) => {
						assert_eq!(
							Defaults,
							vec![Default.to_string()],
							"{} --{} default",
							Verb.Name,
							Each.Flag.Name
						)
					},

					None => {
						assert!(
							Defaults.is_empty(),
							"{} --{} unexpected default {Defaults:?}",
							Verb.Name,
							Each.Flag.Name
						)
					},
				}

				let Possible: Vec<String> = Arg
					.get_possible_values()
					.iter()
					.map(|Each| Each.get_name().to_string())
					.collect();

				let Expected_Possible: Vec<String> = Each
					.Flag
					.Values
					.iter()
					.map(|Each| Each.to_string())
					.collect();

				let Owner_Validated = Owner_Validated_Value_Flags
					.iter()
					.any(|(Verb_Name, Flag_Name)| {
						*Verb_Name == Verb.Name && *Flag_Name == Each.Flag.Name
					});

				if Owner_Validated {
					assert!(
						!Each.Flag.Values.is_empty(),
						"{} --{} owner-validated values must be non-empty",
						Verb.Name, Each.Flag.Name
					);

					assert!(
						Possible.is_empty(),
						"{} --{} must stay clap free-form so parse/help/errors are unchanged",
						Verb.Name, Each.Flag.Name
					);
				} else {
					assert_eq!(
						Possible, Expected_Possible,
						"{} --{} possible values",
						Verb.Name, Each.Flag.Name
					);
				}
			}

			let Clap_Positionals: Vec<String> = Args
				.iter()
				.filter(|Each| {
					Each.is_positional() && Each.get_long().is_none()
				})
				.map(|Each| Each.get_id().as_str().to_string())
				.collect();

			let Row_Positionals: Vec<String> = Verb
				.Positionals
				.iter()
				.map(|Each| (*Each).to_string())
				.collect();

			assert_eq!(
				Clap_Positionals, Row_Positionals,
				"{}: positionals differ",
				Verb.Name
			);
		}
	}

	/// Completion scripts name every verb and flag, and unknown shells are
	/// refused.
	#[test]
	fn Completions_Name_Every_Verb_And_Flag() {
		for Shell in ["bash", "zsh", "powershell"] {
			let Script =
				Render_Completions(Shell).expect("render completion script");

			for Verb in Verbs() {
				assert!(
					Script.contains(Verb.Name),
					"{Shell} completions miss verb {}",
					Verb.Name
				);

				for Each in Verb.Flags {
					let Flag = format!("--{}", Each.Flag.Name);

					assert!(
						Script.contains(&Flag),
						"{Shell} completions miss {Flag} for {}",
						Verb.Name
					);
				}
			}
		}

		assert!(Render_Completions("nushell").is_err());
	}

	/// unknown values case-insensitively, hints never reject.
	#[test]
	fn Flag_Completion_And_Validation_Use_Registry_Values() {
		assert!(Format.Accepts("esm"));

		assert!(Format.Accepts("ESM"));

		assert!(!Format.Accepts("system"));

		assert_eq!(Format.Complete("es"), vec!["esm", "esmodule"]);

		assert!(Module.Accepts("anything"));

		assert_eq!(
			Module.Complete("node"),
			vec!["nodenext", "node16", "node18", "node20"]
		);

		assert_eq!(Complete("Bundle", "--For"), vec![String::from("--Format")]);
	}

	/// The Compile projection, script renderer and invocation validator use the
	/// typed registry rows.
	#[test]
	fn Compile_Projection_Uses_Registered_Flags_And_Rejects_Unregistered_Ones()
	{
		let Args = Compile_Command("Configuration/Source/NPM", "Target/NPM")
			.expect("compile command");

		assert_eq!(Args[0], Compile);

		assert_eq!(Args[1], format!("--{}", Input.Name));

		assert_eq!(Args[2], "Configuration/Source/NPM");

		assert_eq!(Args[3], format!("--{}", Output.Name));

		assert_eq!(Args[4], "Target/NPM");

		assert_eq!(Args[5], format!("--{}", Parallel.Name));

		assert!(
			Validate_Invocation(
				Compile,
				&["--Input", "in", "--Output", "out", "--Parallel"]
			)
			.is_ok()
		);

		let Script = Render_Prepublish_Script().expect("prepublish script");

		assert!(
			Script.contains(
				&Compile_Script_Command(
					"Configuration/Source/NPM",
					"Target/NPM"
				)
				.expect("npm script command")
			)
		);

		assert!(
			Script.contains(
				&Compile_Script_Command(
					"Configuration/Source/Bin",
					"Target/Bin"
				)
				.expect("bin script command")
			)
		);

		assert!(!Verb_Names().is_empty());

		assert!(!Compile_Flag_Names().is_empty());

		assert!(Command("UnknownVerb", &[]).is_err());

		assert!(Command(Compile, &[("Unregistered", None)]).is_err());

		assert!(Command(Compile, &[(Input.Name, Some("in"))]).is_err());

		assert!(
			Validate_Invocation(
				Compile,
				&["--Input", "in", "--Output", "out", "--Unregistered"]
			)
			.is_err()
		);

		assert!(
			Validate_Invocation("UnknownVerb", &["--Input", "in"]).is_err()
		);

		assert!(Validate_Invocation(Compile, &["--Input", "in"]).is_err());
	}

	#[test]
	fn Owner_Validated_Value_Flags_Enforce_Closed_Sets_Case_Insensitively() {
		for (Verb_Name, Flag_Name) in Owner_Validated_Value_Flags {
			let Flag = Flag_Of(*Verb_Name, *Flag_Name)
				.expect("owner-validated flag exists in the registry");

			assert!(
				!Flag.Flag.Values.is_empty(),
				"{Verb_Name} --{Flag_Name} must declare closed values"
			);

			for Value in Flag.Flag.Values {
				let Value = *Value;

				assert!(Flag.Flag.Accepts(Value));

				assert!(Flag.Flag.Accepts(&Value.to_ascii_uppercase()));
			}

			assert!(!Flag.Flag.Accepts("__not_a_registered_value__"));
		}

		for (Format_Value, Platform_Value) in [
			("esm", "node"),
			("ESMODULE", "BROWSER"),
			("commonjs", "Neutral"),
			("UMD", "browser"),
		] {
			assert!(
				Validate_Invocation(
					"Bundle",
					&[
						"--Entry", "entry.js",
						"--Out", "out.js",
						"--Format", Format_Value,
						"--Platform", Platform_Value,
					],
				)
				.is_ok(),
				"Bundle --Format {Format_Value} --Platform {Platform_Value}"
			);
		}

		assert!(
			Validate_Invocation(
				"Bundle",
				&["--Entry", "entry.js", "--Out", "out.js", "--Format", "system"]
			)
			.is_err()
		);

		assert!(
			Validate_Invocation(
				"Bundle",
				&["--Entry", "entry.js", "--Out", "out.js", "--Platform", "deno"]
			)
			.is_err()
		);
	}

	#[test]
	fn Prepublish_Script_Matches_CheckedIn_File() {
		let Script = Render_Prepublish_Script().expect("prepublish script");

		let Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration/Source/prepublishOnly.sh");

		let Checked_In = std::fs::read_to_string(&Path)
			.expect("read checked-in Configuration/Source/prepublishOnly.sh");

		assert_eq!(
			Script, Checked_In,
			"prepublishOnly.sh drifted from Registry::Render_Prepublish_Script; update the renderer or regenerate through its owner"
		);
	}
}

use std::fmt::Write as _;
