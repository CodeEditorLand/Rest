//! # CLI::Run::Build::Watch::AtlasNodes: the Watch machine's Atlas nodes
//!
//! ## Contract
//!
//! - `NODES`: `Composite::Structure::Atlas::Node::Struct::Text` lines for the
//!   `Rest.Watch` state machine, its eight states and its thirteen guarded
//!   transitions.
//! - `MUST` stay equal to `Machine::Rows()` and `Machine::States()`; the
//!   `WatchAtlas` test parses this constant and checks every transition.
//!
//! ## Limits
//!
//! - A declaration only: Exchange scans the constant into the Atlas; the live
//!   watcher does not read it.
//! - The parent is the `Machine.rs` file node so the semantic tree connects to
//!   its source; the node file itself is the `nodes` attribute.

/// The Atlas nodes of the Watch state machine.
pub const NODES: &str = r#"Rest.Watch|StateMachine|Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/Machine.rs|nodes=Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/AtlasNodes.rs,owner=Rest,version=0.1
Rest.Watch.Idle|State|Rest.Watch|
Rest.Watch.Watching|State|Rest.Watch|
Rest.Watch.Classified|State|Rest.Watch|
Rest.Watch.Compiling|State|Rest.Watch|
Rest.Watch.Realizing|State|Rest.Watch|
Rest.Watch.Applying|State|Rest.Watch| 
Rest.Watch.Failed|State|Rest.Watch|
Rest.Watch.Backoff|State|Rest.Watch|
Rest.Watch.Transition.Idle.Start|Transition|Rest.Watch|From=Idle,Event=Start,To=Watching,Guard=Watch
Rest.Watch.Transition.Watching.Change|Transition|Rest.Watch|From=Watching,Event=Change,To=Classified,Guard=Change
Rest.Watch.Transition.Classified.Compile|Transition|Rest.Watch|From=Classified,Event=Compile,To=Compiling,Guard=Classify
Rest.Watch.Transition.Classified.Ignore|Transition|Rest.Watch|From=Classified,Event=Ignore,To=Watching,Guard=Classify
Rest.Watch.Transition.Compiling.Compiled|Transition|Rest.Watch|From=Compiling,Event=Compiled,To=Realizing,Guard=Compile
Rest.Watch.Transition.Compiling.Fail|Transition|Rest.Watch|From=Compiling,Event=Fail,To=Failed,Guard=Compile
Rest.Watch.Transition.Realizing.Realized|Transition|Rest.Watch|From=Realizing,Event=Realized,To=Applying,Guard=Realize
Rest.Watch.Transition.Realizing.Fail|Transition|Rest.Watch|From=Realizing,Event=Fail,To=Failed,Guard=Realize
Rest.Watch.Transition.Applying.Applied|Transition|Rest.Watch|From=Applying,Event=Applied,To=Watching,Guard=Apply
Rest.Watch.Transition.Applying.Fail|Transition|Rest.Watch|From=Applying,Event=Fail,To=Failed,Guard=Apply
Rest.Watch.Transition.Failed.Retry|Transition|Rest.Watch|From=Failed,Event=Retry,To=Backoff,Guard=Retry
Rest.Watch.Transition.Backoff.Resume|Transition|Rest.Watch|From=Backoff,Event=Resume,To=Watching,Guard=Retry
Rest.Watch.Transition.Watching.Stop|Transition|Rest.Watch|From=Watching,Event=Stop,To=Idle,Guard=Stop
"#;
