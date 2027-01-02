//! # CLI::Parser::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `ParserRootRow`: the clap root parser named `Rest` with one optional
//!   `CLI::Parser::Verb::ParserVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn` dispatches the declared
//!   default `Walk` verb for it (mechanism: `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Run::Fn` owns dispatch.
//! - Does not define the verb set; `CLI::Parser::Verb::ParserVerbEnum` owns it.
//! - Nothing at this level: declaration file.
//!
//! Because: clap derives a parser from a struct while the verbs are an enum;
//! this struct is the single carrier of that enum.
Hosted::CLI_Root! {
	ParserRootRow,

	author,

	name = "Rest",

	version = crate::CLI::Parser::Version::Identity,

	about = "Rest: the TypeScript compiler and the VS Code output pipeline",

	verb = crate::CLI::Parser::Verb::ParserVerbEnum,
}

use clap::Parser;
