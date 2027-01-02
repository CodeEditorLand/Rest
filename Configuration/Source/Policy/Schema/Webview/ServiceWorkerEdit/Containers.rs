//! # Policy::Schema::Webview::ServiceWorkerEdit::Containers: wrap the ServiceWorkerEdit policy rows as Container rows

// Wrap every service-worker edit as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Rewrite::Shapes::Webview::Patch::Service_Worker_Edits::Const
		.iter(), |Row: &(&str, &str, &str)| format!("ServiceWorkerEdit@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
