//! # Bundler::Options::New: default options for one entry file

impl Options {
	/// Default options for one entry file.
	pub fn Fn(Entry: PathBuf, Out: PathBuf) -> Self {
		Self {
			CWD: None,

			Entries: vec![Entry],

			EntryNames: Vec::new(),

			OutDir: None,

			OutFile: Some(Out),

			Format: Some(OutputFormat::Iife),

			Platform: Some(Platform::Browser),

			Target: None,

			Minify: false,

			TreeShaking: true,

			External: Vec::new(),

			ExternalBare: false,

			SourceMap: None,

			Alias: Vec::new(),

			EntryFileNames: None,

			Define: Vec::new(),

			ModuleTypes: Vec::new(),

			Banner: None,

			KeepNames: false,

			CodeSplitting: None,

			PreserveModules: false,

			PreserveModulesRoot: None,
		}
	}
}

use std::path::PathBuf;

use rolldown::{OutputFormat, Platform};

use super::BundlerOptionsRow as Options;
