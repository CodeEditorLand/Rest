//! # Server::Product::Services


/// The service tokens the whole-tree `Apply` pass may materialise.
///
/// The update contracts are registration surfaces and the gallery provider is
/// installed beside a copied upstream module by `Substitute::Install`; only
/// the telemetry re-export is safe to apply here.
pub(crate) const Const:&[&str] = &["telemetryService"];

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;
