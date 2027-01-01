//! # CLI::Run::Fn: dispatch one parsed verb to the module that owns it
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the module that owns it; `None` dispatches the declared default `Walk`
//!   verb with `Verb::DefaultRoot`, `Verb::DefaultPattern`,
//!   `Verb::DefaultExclude`, `Verb::DefaultOutput` and `Parallel` off.
//! - `MUST` cover every `CLI::Parser::Verb::ParserVerbEnum` variant with a
//!   named arm (mechanism: exhaustive `match`).
//! - `MUST` dispatch `Compile` and `Watch` through `Run::Options::Fn` so both
//!   verbs honour the same compiler flags.
//! - Refuses a verb error by returning it; the default walk's `Parallel` error
//!   is mapped to an `anyhow::Error`.
//! - `MUST` initialize the process-wide Rayon pool once from
//!   `Hosted::Execution::Topology::Topology::Maintain().Rayon` when a verb is
//!   dispatched so every direct `par_iter` pass shares the memory-aware worker
//!   count (mechanism: `Hosted::Execution::Rayon::Ensure_Global`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the `CLI::Run` modules do.

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns `anyhow::Error` from the selected verb, or the walk's parallel
/// builder failure.
pub async fn Fn(Verb: Option<ParserVerbEnum>) -> anyhow::Result<()> {
	if Verb.is_some() {
		Hosted::Execution::Rayon::Ensure_Global(
			Hosted::Execution::Topology::Topology::Maintain().Rayon,
		);
	}

	match Verb {
		Some(ParserVerbEnum::Walk {
			Root,
			Pattern,
			Exclude,
			Parallel,
			Output,
		}) => Walk::Fn(&Root, &Pattern, &Exclude, Parallel, &Output).await,

		Some(ParserVerbEnum::Compile {
			Input,
			Output,
			Target,
			Module,
			SourceMaps,
			UseDefineForClassFields,
			JSX,
			Minify,
			Mangle,
			StripComments,
			Generated,
			Parallel,
			Exclude,
			Define,
			DefineFile,
		}) => {
			Compile::Fn::Fn(&Compile::BuildCompileRow {
				Input,
				Output,
				Target,
				Module,
				SourceMaps,
				UseDefineForClassFields,
				JSX,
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

		Some(ParserVerbEnum::Bundle {
			Entry,
			Out,
			Format,
			Platform,
			Target,
			Minify,
			SourceMaps,
			External,
			Define,
			DefineFile,
			Alias,
			Banner,
			KeepNames,
		}) => {
			Bundle::Fn::Fn(&Bundle::BuildBundle {
				Entry,
				Out,
				Format,
				Platform,
				Target,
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

		Some(ParserVerbEnum::WorkbenchBundle { Request, Out }) => {
			WorkbenchBundle::Fn::Fn(&WorkbenchBundle::BuildWorkbenchBundle {
				Request,
				Out,
			})
		},

		Some(ParserVerbEnum::Watch {
			Input,
			Output,
			Target,
			Module,
			SourceMaps,
			UseDefineForClassFields,
			JSX,
			Minify,
			Mangle,
			StripComments,
			Generated,
			Live,
			Port,
			Variant,
		}) => {
			Watch::Fn::Fn(&Watch::BuildWatch {
				Input,
				Output,
				Target,
				Module,
				SourceMaps,
				UseDefineForClassFields,
				JSX,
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

		Some(ParserVerbEnum::Land) => crate::Land::Fn().await,

		Some(ParserVerbEnum::Reach) => Reach::Fn(),

		Some(ParserVerbEnum::Explore) => Explore::Fn(),

		Some(ParserVerbEnum::Model) => Model::Fn(),

		Some(ParserVerbEnum::Fact) => Fact::Fn(),

		Some(ParserVerbEnum::History { Path, Out, Cursor, GitRoot, JSON }) => {
			History::Fn::Fn(
				&Path,
				Out.as_deref(),
				Cursor.as_deref(),
				GitRoot.as_deref(),
				JSON,
			)
		},

		Some(ParserVerbEnum::Server) => Server::Fn().await,

		Some(ParserVerbEnum::Artifact { Config }) => {
			Artifact::Fn(Config.as_deref())
		},

		Some(ParserVerbEnum::Provider) => Provider::Fn::Fn(),

		Some(ParserVerbEnum::Completions { Shell }) => Completions::Fn(&Shell),

		None => {
			Walk::Fn(
				crate::CLI::Parser::Verb::DefaultRoot::Const,
				crate::CLI::Parser::Verb::DefaultPattern::Const,
				&[String::from(
					crate::CLI::Parser::Verb::DefaultExclude::Const,
				)],
				false,
				crate::CLI::Parser::Verb::DefaultOutput::Const,
			)
			.await
		},
	}
}

use crate::CLI::Parser::Verb::ParserVerbEnum;
use super::{
	Build::{Artifact, Bundle, Compile, Watch, WorkbenchBundle},
	Completions,
	Inspect::{Explore, Fact, History, Model, Reach},
	Service::{Provider, Server},
	Walk,
};
