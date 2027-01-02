//! # Test::SurfaceFact::Support::Text: a synthetic TypeScript program with one IPC call, channel call, API read and remote-service registration

/// A synthetic TypeScript program with one IPC call, channel call, API read and
/// remote-service registration.
pub const Const: &str = r#"
const channel = getChannel("statusbar");

ipcRenderer.invoke("vscode:message", [1]);

channel.call("statusbar:set", {});

vscode.workspace.openTextDocument("a");

registerMainProcessRemoteService("mainService", proxy);
"#;

use oxc_allocator::Allocator;
use oxc_span::SourceType;
