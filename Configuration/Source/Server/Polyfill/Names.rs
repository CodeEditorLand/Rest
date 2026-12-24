//! # Server::Polyfill::Names


/// The four shell polyfill entries, by file stem.
pub const Const:[&str; 4] =
	["Telemetry", "FileProtocol", "IPCRenderer", "Process"];

use std::path::Path;
use std::path::PathBuf;
