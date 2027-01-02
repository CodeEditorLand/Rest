//! # Rest::CLI::Parser::Registry::Tests: unit tests for registry validity, CLI parity and completions
//!
//! ## Contract
//!
//! - Preserves the former inline `mod Tests` cases verbatim with explicit leaf imports.
//!
//! ## Limits
//!
//! - Test-only leaf; compares the clap tree, registry rows, completions and prepublish projection.

use bbtree::unsync::BBTreeSet;
use clap::CommandFactory;

use super::Verbs::Fn as Verbs;
use super::Flag_Of::Fn as Flag_Of;
use super::Verb_Names::Fn as Verb_Names;
use super::Compile_Flag_Names::Fn as Compile_Flag_Names;
use super::Command::Fn as Command;
use super::Validate_Invocation::Fn as Validate_Invocation;
use super::Compile_Command::Fn as Compile_Command;
use super::Compile_Script_Command::Fn as Compile_Script_Command;
use super::Render_Prepublish_Script::Fn as Render_Prepublish_Script;
use super::Complete::Fn as Complete;
use super::Validate::Fn as Validate;
use super::Render_Completions::Fn as Render_Completions;
use super::Owner_Validated_Value_Flags::Const as Owner_Validated_Value_Flags;
use super::Compile::Const as Compile;
use super::Parallel::Const as Parallel;
use super::Output::Const as Output;
use super::Input::Const as Input;
use super::Module::Const as Module;
use super::Format::Const as Format;
use super::Shell::Const as Shell;
use super::Flag::Struct as Flag;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;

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
