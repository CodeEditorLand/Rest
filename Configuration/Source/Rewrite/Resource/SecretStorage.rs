//! # Rewrite::Resource::SecretStorage: the browser workbench native secret provider option
//!
//! ## Contract
//!
//! - `Fn(Text: &str, FilePath: &str) -> Result<Outcome, Vec<String>>`: parses
//!   the browser workbench entry and replaces the value of the
//!   `secretStorageProvider` object property with
//!   `globalThis.__LAND_SECRET_STORAGE_PROVIDER__` (the provider the route boot
//!   installs from `Sky::Bridge::Function::InstallSecretStorageProvider`);
//!   prepends `Marker`.
//! - `MUST` match the property by name (identifier or string-literal key), not
//!   by emitted text, so an upstream formatting change or an older VS Code
//!   workbench shape still matches the construction option.
//! - `MUST` leave a module without a `secretStorageProvider` property alone
//!   (`Outcome::Absent`) so a workbench version without embedder secret storage
//!   does not fail the build.
//! - Refuses parse errors and an out-of-source span as `Err(Vec<String>)`
//!   (mechanism: `Result`/`match`); a present marker is `AlreadyPresent`.
//!
//! ## Limits
//!
//! - Replaces the first `secretStorageProvider` property found; the browser
//!   workbench entry has one.
//! - Does not itself install the provider global; `InstallHost` in Sky does.
//! - Does not rewrite the Electron workbench entry, whose
//!   `NativeSecretStorageService` already uses the OS keyring through its own
//!   encryption service.
//!
//! Because: the browser workbench boot otherwise constructs
//! `LocalStorageSecretStorageProvider(new TransparentCrypto())`, storing
//! secrets and authentication sessions unencrypted in webview storage.

/// Replace the browser workbench `secretStorageProvider` option with the
/// route-installed native provider global.
///
/// # Errors
///
/// Returns the parse diagnostics, a message when the property span is outside
/// the source, or the `Patch` refusal formatted with `Debug`.
pub fn Fn(Text: &str, FilePath: &str) -> Result<Outcome, Vec<String>> {
	let Marker =
		Store::Foundation::Vocabulary::Marker::Secret_Storage_Provider::Const;

	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors: Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Found: None };

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Collector);

	let (Start, End) = match Collector.Found {
		Some(Each) => Each,

		None => return Ok(Outcome::Absent),
	};

	let Expected = match Text.get(Start..End) {
		Some(Each) => Each.to_string(),

		None => {
			return Err(vec![format!(
				"{}: the secretStorageProvider span is outside the source",
				FilePath
			)]);
		},
	};

	let Replacement = format!(
		"globalThis.{}",

		Store::Foundation::Vocabulary::Marker::Secret_Storage_Provider_Global::Const
	);

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::PatchEdit { End, Expected, Replacement, Start }],
	) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

/// Collects the value span of the first `secretStorageProvider` object
/// property.
struct Collector {
	Found: Option<(usize, usize)>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		let Matches = match &It.key {
			PropertyKey::StaticIdentifier(Ident) => {
				Ident.name.as_str() == "secretStorageProvider"
			},

			PropertyKey::StaticStringLiteral(Each) => {
				Each.value.as_str() == Some("secretStorageProvider")
			},

			PropertyKey::StringLiteral(Each) => {
				Each.value.as_str() == Some("secretStorageProvider")
			},

			_ => false,
		};

		if Matches {
			let Span = It.value.span();

			self.Found = Some((Span.start as usize, Span.end as usize));
		}

		walk::walk_object_property(self, It);
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{ObjectProperty, PropertyKey},
			GetSpan,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Contract::Outcome::ContractOutcomeEnumType as Outcome;
