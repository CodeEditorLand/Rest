//! # Bundle::Entry: one file in a bundle
//!
//! ## What this is
//!
//! A source path, the module name it exports under, and whether it is an
//! entry point.
//!
//! ## Why it exists
//!
//! The builder needs to tell an entry point from a dependency it merely
//! read. Naming the three facts here means `Add` takes one value instead of
//! three arguments and the distinction cannot be lost in a `bool`.
//!
//! ## What it refuses
//!
//! - A missing source: `Source` is mandatory and owned.
//! - A second spelling of "entry": `IsEntry` is the one flag, and `Root`
//!   is the only constructor that sets it.

/// One file in a bundle.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The path to the source file.
	pub Source:String,

	/// The module name the file exports under.
	pub ModuleName:Option<String>,

	/// Whether the file is an entry point.
	pub IsEntry:bool,
}

impl Struct {
	/// A dependency of the bundle.
	pub fn Fn(Source:impl Into<String>) -> Self {
		Self {
			Source:Source.into(),

			ModuleName:None,

			IsEntry:false,
		}
	}

	/// An entry point of the bundle.
	pub fn Root(Source:impl Into<String>) -> Self {
		Self {
			Source:Source.into(),

			ModuleName:None,

			IsEntry:true,
		}
	}

	/// Set the module name this file exports under.
	pub fn With(mut self, Name:impl Into<String>) -> Self {
		self.ModuleName = Some(Name.into());

		self
	}
}
