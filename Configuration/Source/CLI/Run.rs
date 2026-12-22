//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the module that owns it; `None` dispatches the declared default `Walk`
//!   verb with `Verb::DefaultRoot`, `Verb::DefaultPattern`,
//!   `Verb::DefaultExclude`, `Verb::DefaultOutput` and `Parallel` off.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` dispatch `Compile` and `Watch` through `Run::Options::Fn` so both
//!   verbs honour the same compiler flags.
//! - Refuses a verb error by returning it; the default walk's `Parallel` error
//!   is mapped to an `anyhow::Error` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the `CLI::Run` modules do.
//! - The default walk's `Sequential` result is not returned as an error.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Walk` is a private helper used by the `Walk` arm
//! and the `None` arm alone.

use crate::CLI::Verb::Enum;

pub mod Artifact;

pub mod Bundle;

pub mod Compile;

pub mod Explore;

pub mod Fact;

pub mod History;

pub mod Model;

pub mod Options;

pub mod Provider;

pub mod Reach;

pub mod Record;

pub mod Server;

pub mod Store;

pub mod Watch;

pub mod WorkbenchBundle;

/// Run the walk with one set of options.
async fn Walk(
	Root:&str,

	Pattern:&str,

	Exclude:&[String],

	Parallel:bool,

	Output:&str,
) -> anyhow::Result<()> {
	let Options = crate::CLI::Options::Struct::Fn(
		Root, Pattern, Exclude, Parallel, Output,
	);

	let Entry = crate::CLI::Entry::Struct::Fn(&Options);

	match Entry.Parallel {
		true => {
			crate::CLI::Parallel::Fn(Entry)
				.await
				.map_err(anyhow::Error::msg)?;
		},

		false => {
			crate::CLI::Sequential::Fn(Entry).await;
		},
	}

	Ok(())
}

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns `anyhow::Error` from the selected verb, or the walk's parallel
/// builder failure.
pub async fn Fn(Verb:Option<Enum>) -> anyhow::Result<()> {
	match Verb {
		Some(Enum::Walk { Root, Pattern, Exclude, Parallel, Output }) => {
			Walk(&Root, &Pattern, &Exclude, Parallel, &Output).await
		},

		Some(Enum::Compile {
			Input,
			Output,
			Target,
			Module,
			SourceMaps,
			UseDefineForClassFields,
			Minify,
			Mangle,
			StripComments,
			Generated,
			Parallel,
			Exclude,
			Define,
			DefineFile,
		}) => {
			Compile::Fn(&Compile::Struct {
				Input,
				Output,
				Target,
				Module,
				SourceMaps,
				UseDefineForClassFields,
				Minify,
				Mangle,
				StripComments,
				Generated,
				Parallel,
				Exclude,
				Define,
				DefineFile,
			})
			.await
		},

		Some(Enum::Bundle {
			Entry,
			Out,
			Format,
			Platform,
			Minify,
			SourceMaps,
			External,
			Define,
			DefineFile,
			Alias,
			Banner,
			KeepNames,
		}) => {
			Bundle::Fn(&Bundle::Struct {
				Entry,
				Out,
				Format,
				Platform,
				Minify,
				SourceMaps,
				External,
				Define,
				DefineFile,
				Alias,
				Banner,
				KeepNames,
			})
		},

		Some(Enum::WorkbenchBundle { Request, Out }) => {
			WorkbenchBundle::Fn(&WorkbenchBundle::Struct { Request, Out })
		},

		Some(Enum::Watch {
			Input,
			Output,
			Target,
			Module,
			SourceMaps,
			UseDefineForClassFields,
			Minify,
			Mangle,
			StripComments,
			Generated,
			Live,
			Port,
			Variant,
		}) => {
			Watch::Fn(&Watch::Struct {
				Input,
				Output,
				Target,
				Module,
				SourceMaps,
				UseDefineForClassFields,
				Minify,
				Mangle,
				StripComments,
				Generated,
				Live,
				Port,
				Variant,
			})
			.await
		},

		Some(Enum::Land) => crate::Land::Fn().await,

		Some(Enum::Reach) => Reach::Fn(),

		Some(Enum::Explore) => Explore::Fn(),

		Some(Enum::Model) => Model::Fn(),

		Some(Enum::Fact) => Fact::Fn(),

		Some(Enum::History { Path, Out, Cursor, GitRoot, Json }) => {
			History::Fn(
				&Path,
				Out.as_deref(),
				Cursor.as_deref(),
				GitRoot.as_deref(),
				Json,
			)
		},

		Some(Enum::Server) => Server::Fn().await,

		Some(Enum::Artifact { Config }) => Artifact::Fn(Config.as_deref()),

		Some(Enum::Provider) => Provider::Fn(),

		None => {
			Walk(
				crate::CLI::Verb::DefaultRoot,
				crate::CLI::Verb::DefaultPattern,
				&[String::from(crate::CLI::Verb::DefaultExclude)],
				false,
				crate::CLI::Verb::DefaultOutput,
			)
			.await
		},
	}
}
