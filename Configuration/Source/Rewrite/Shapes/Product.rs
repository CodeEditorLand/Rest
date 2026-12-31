//! # Rewrite::Shapes::Product: replace VS Code's build-time product identity with Land's
//!
//! ## Contract
//!
//! - `Apply(Text: &str) -> Option<String>`: replaces each declared `From`
//!   string with its Land `To` string (mechanism: `str::replace`), returning
//!   `None` when nothing matched.
//! - `Replacements::Pairs()`: the identity pairs, longest `From` first so a
//!   specific identity (`.vscode-oss-shared`) is not eaten by its generic
//!   suffix (`code-oss`). The right-hand side values are read from the
//!   generated `Common::Generated::ProductIdentity` projection (projected from
//!   `Element/Sky/Public/product.json` by `Maintain Codegen Identity`); only
//!   the upstream OSS `From` literals and the composition of derived values
//!   (`Microsoft.CodeOSS` = nameLong + `.Editor`, `code-tunnel-oss` =
//!   urlProtocol + `-tunnel`, `code-oss://` = urlProtocol + `://`) live here.
//! - `MUST` be idempotent: a replaced string no longer contains its `From`
//!   form, so a second pass returns `None` (mechanism: `Text.contains`).
//! - `MUST` map the upstream OSS identity to the values
//!   `Element/Sky/Public/product.json` declares; `Table_Matches_Product_JSON`
//!   fails when either side changes alone.
//!
//! ## Limits
//!
//! - Plain text replacement on the compiled output, exactly as the retired
//!   transform did: an obfuscated upstream string is missed and the upstream
//!   value survives.
//!
//! Because: VS Code's build scripts embed "Code - OSS" identity in compiled JS
//! and HTML; the workbench reads `product.json` at runtime, but strings baked
//! into modules are only fixed by rewriting the emitted text.

pub mod Replacements;

pub mod Apply;

/// Renderer boot gallery fallback generated from the authored product document.
pub mod Gallery_Program;

#[cfg(test)]
#[path = "Product/Tests/Tests.rs"]
mod Tests;
