//! # CLI::Run::Completions: print a shell completion script from the typed CLI registry
//!
//! ## Contract
//!
//! - `Fn(Shell) -> anyhow::Result<()>`: print the completion script
//!   `CLI::Parser::Registry::Render_Completions::Fn` renders for the parsed shell
//!   (`bash`, `zsh` or `powershell`); a shell the registry does not know is
//!   returned as an error.
//!
//! ## Limits
//!
//! - Owns no verb, flag or candidate list; `CLI::Parser::Registry` owns them.

/// Print the completion script for the requested shell.
///
/// # Errors
///
/// Returns the registry's unknown-shell message when `Shell` is not one of the
/// supported shells.
pub fn Fn(Shell: &str) -> anyhow::Result<()> {
	let Script = crate::CLI::Parser::Registry::Render_Completions::Fn(Shell)
		.map_err(anyhow::Error::msg)?;

	print!("{Script}");

	Ok(())
}
