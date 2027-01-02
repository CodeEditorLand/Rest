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
//!
//! ## Hierarchy
//!
//! - Types: Flag (+impl Accepts/Complete), Verb_Flag, Verb.
//! - Constants/static rows: 10 Default_* leaves, Owner_Validated_Value_Flags, 34 `Flag` static row leaves, 15 verb-name const leaves.
//! - Function leaves: 23 former functions (3 const fns Required/Optional/Default_To, 15 public helpers, 5 private completion helpers); `Tests` holds the former inline test module (7 tests).

pub mod Flag;

pub mod Verb_Flag;

pub mod Verb;

pub mod Required;

pub mod Optional;

pub mod Default_To;

pub mod Default_Root;

pub mod Default_Pattern;

pub mod Default_Exclude;

pub mod Default_Output;

pub mod Default_Compile_Exclude;

pub mod Default_Target;

pub mod Default_Module;

pub mod Default_Bundle_Format;

pub mod Default_Platform;

pub mod Default_Shell;

pub mod Owner_Validated_Value_Flags;

pub mod Root;

pub mod Pattern;

pub mod Exclude;

pub mod Parallel;

pub mod Output;

pub mod Input;

pub mod Target;

pub mod Module;

pub mod SourceMaps;

pub mod UseDefineForClassFields;

pub mod JSX;

pub mod Minify;

pub mod Mangle;

pub mod StripComments;

pub mod Generated;

pub mod Define;

pub mod DefineFile;

pub mod Entry;

pub mod Out;

pub mod Format;

pub mod Platform;

pub mod External;

pub mod Alias;

pub mod Banner;

pub mod KeepNames;

pub mod Request;

pub mod Live;

pub mod Port;

pub mod Variant;

pub mod Cursor;

pub mod GitRoot;

pub mod JSON;

pub mod Config;

pub mod Shell;

pub mod Walk;

pub mod Compile;

pub mod Bundle;

pub mod WorkbenchBundle;

pub mod Watch;

pub mod Land;

pub mod Reach;

pub mod Explore;

pub mod Model;

pub mod Fact;

pub mod History;

pub mod Server;

pub mod Artifact;

pub mod Provider;

pub mod Completions;

pub mod Verbs;

pub mod Find;

pub mod Flags_Of;

pub mod Flag_Of;

pub mod Verb_Names;

pub mod Flag_Names;

pub mod Compile_Flag_Names;

pub mod Command;

pub mod Validate_Invocation;

pub mod Compile_Command;

pub mod Compile_Script_Command;

pub mod Render_Prepublish_Script;

pub mod Complete;

pub mod Validate;

pub mod Render_Completions;

pub mod Verb_Words;

pub mod Flag_Words;

pub mod Bash;

pub mod Zsh;

pub mod PowerShell;

#[cfg(test)]
mod Tests;
