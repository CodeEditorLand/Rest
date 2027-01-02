//! # Policy::Schema::Rewrite::PayloadDisabled::Containers: wrap the PayloadDisabled policy rows as Container rows

// Wrap every disabled payload as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, [("PartZIndex", "the injected z-index ladder broke workbench layering: HTML .monaco-action-bar menus rendered behind the workbench; remove this row to re-enable the preserved PartZIndex payload")].into_iter(), |Row: (&str, &str)| format!("PayloadDisabled@{}", Row.0), |Row| Row);

use super::{Kind::Struct, Preset::Struct as Preset};
