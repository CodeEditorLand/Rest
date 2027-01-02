//! # Policy::Schema::Server::Service::Containers: wrap the Service policy rows as Container rows

// Wrap every server service token as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Server::Product::Services::Const
		.iter(), |Service: &&str| format!("ServerService@{}", Service), |Service| *Service);

use super::{Kind::Struct, Preset::Struct as Preset};
