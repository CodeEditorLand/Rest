//! # Test::Build::Extension::Convert::Convert_Tree: convert one compiled extension test output tree to CommonJS
//!
//! ## Contract
//!
//! - `Fn(Out, Escape) -> anyhow::Result<(usize, bool)>`: detects static ESM syntax, runs Rolldown preserved-modules CommonJS conversion with the escape patterns external, copies the modules back, strips absolute module-path comments, ensures a `"use strict";` directive and refuses leftover ESM syntax.
//!
//! ## Limits
//!
//! - Uses a temporary directory under the system temp directory (removed on finish); converted outputs carry no source maps.

/// Convert one compiled extension test output tree to CommonJS.
pub(in crate::Test::Build::Extension) fn Fn(Out: &Path, Escape: &[&str]) -> anyhow::Result<(usize, bool)> {
	if !Out.is_dir() {
		return Ok((0, false));
	}

	let mut Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Out, &mut Files)?;

	Files.sort();

	let mut Stale = false;

	for File in &Files {
		if Has_Esm_Syntax(&std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?) {
			Stale = true;

			break;
		}
	}

	if !Stale {
		Ensure_Strict(Out)?;

		return Ok((Files.len(), false));
	}

	let Absolute = Hosted::File::Reads::Canonical::Resolve(Out).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: canonicalize {}: {Cause}",
			Out.display()
		)
	})?;

	let Out_Plain = Absolute.as_path();

	let mut Entries: Vec<PathBuf> = Vec::new();

	for File in &Files {
		Entries.push(Out_Plain.join(File.strip_prefix(Out).map_err(
			|Cause| {
				anyhow::anyhow!(
					"test extension: relative path {}: {Cause}",
					File.display()
				)
			},
		)?));
	}

	let Temp = std::env::temp_dir().join(format!(
		"land-test-ext-cjs-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Temp);

	std::fs::create_dir_all(&Temp).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: cannot create {}: {Cause}",
			Temp.display()
		)
	})?;

	let mut External: Vec<String> = vec!["*.json".to_string()];

	for Pattern in Escape {
		External.push((*Pattern).to_string());
	}

	if let Err(Cause) =
		crate::Bundler::Run::Fn(crate::Bundler::Options::BundlerOptionsRow {
			Alias: Vec::new(),

			Banner: None,

			CWD: Some(Out_Plain.to_path_buf()),

			CodeSplitting: None,

			Define: Vec::new(),

			Entries,

			EntryFileNames: None,

			EntryNames: Vec::new(),

			External,

			ExternalBare: true,

			Format: Some(rolldown::OutputFormat::Cjs),

			KeepNames: false,

			Minify: false,

			ModuleTypes: Vec::new(),

			OutDir: Some(Temp.clone()),

			OutFile: None,

			Platform: Some(rolldown::Platform::Node),

			PreserveModules: true,

			PreserveModulesRoot: Some(Out_Plain.to_string_lossy().into_owned()),

			SourceMap: None,

			Target: None,

			TreeShaking: false,
		}) {
		let _ = std::fs::remove_dir_all(&Temp);

		return Err(anyhow::anyhow!(
			"test extension: convert {} to CommonJS: {Cause}",
			Out.display()
		));
	}

	let Copied = Copy_Js(&Temp, &Temp, Out_Plain)?;

	let _ = std::fs::remove_dir_all(&Temp);

	if Copied == 0 {
		return Err(anyhow::anyhow!(
			"test extension: CommonJS conversion of {} emitted no modules",
			Out.display()
		));
	}

	let Out_Text = Out_Plain.to_string_lossy().replace('\\', "/");

	let Out_Text = Out_Text.trim_end_matches('/').to_string();

	let mut Final_Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Out_Plain, &mut Final_Files)?;

	Final_Files.sort();

	for File in &Final_Files {
		let Relative = File
			.strip_prefix(Out_Plain)
			.or_else(|_| File.strip_prefix(Out))
			.unwrap_or(File)
			.to_string_lossy()
			.replace('\\', "/");

		let Comment = format!("// {Out_Text}/{Relative}");

		let Text = std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?;

		let Lines: Vec<&str> =
			Text.lines().filter(|Line| Line.trim() != Comment).collect();

		let mut Cleaned = format!("{}\n", Lines.join("\n"));

		if !Has_Strict_Directive(&Cleaned) {
			Cleaned = format!("\"use strict\";\n{Cleaned}");
		}

		if Cleaned != Text {
			Hosted::File::Writes::WriteChanged::Fn(File, &Cleaned).map_err(
				|Cause| {
					anyhow::anyhow!(
						"test extension: cannot write {}: {Cause}",
						File.display()
					)
				},
			)?;
		}
	}

	for File in &Final_Files {
		if Has_Esm_Syntax(&std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?) {
			return Err(anyhow::anyhow!(
				"test extension: CommonJS conversion left ESM syntax in {}",
				File.display()
			));
		}
	}

	Ok((Copied, true))
}

static NEXT: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

use std::path::{Path, PathBuf};

use super::super::Stage::Collect_Js::Fn as Collect_Js;
use super::super::Stage::Copy_Js::Fn as Copy_Js;
use super::super::Syntax::Ensure_Strict::Fn as Ensure_Strict;
use super::super::Syntax::Has_Esm_Syntax::Fn as Has_Esm_Syntax;
use super::super::Syntax::Has_Strict_Directive::Fn as Has_Strict_Directive;
