//! # Bundler::Options::New: default options for one entry file

use std::path::PathBuf;

use rolldown::{OutputFormat, Platform};

use super::Struct as Options;

impl Options {
	/// Default options for one entry file.
	pub fn Fn(Entry:PathBuf, Out:PathBuf) -> Self {
		Self {
			Cwd:None,

			Entries:vec![Entry],

			OutDir:None,

			OutFile:Some(Out),

			Format:Some(OutputFormat::Iife),

			Platform:Some(Platform::Browser),

			Minify:false,

			TreeShaking:true,

			External:Vec::new(),

			SourceMap:None,

			Alias:Vec::new(),

			EntryFileNames:None,

			Define:Vec::new(),

			Banner:None,

			KeepNames:false,

			CodeSplitting:None,
		}
	}
}
