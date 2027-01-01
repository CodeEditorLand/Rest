//! # Disable::Body: the inert body that replaces a disabled module

/// The inert body that replaces a disabled module.
pub const Const: &str = "// [Land] disabled by DisableUnusedServices \
                       transform.\nexport default {};\n";
