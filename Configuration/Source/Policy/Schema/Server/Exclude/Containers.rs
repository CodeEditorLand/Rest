//! # Policy::Schema::Server::Exclude::Containers: wrap the Exclude policy rows as Container rows

crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Server::Gate::Exclude::Const
		.iter(), |Fragment: &&str| format!("ServerExclude@{}", Fragment), |Fragment| *Fragment);

use super::{Kind::Struct, Preset::Struct as Preset};
