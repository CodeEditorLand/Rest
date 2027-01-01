//! # CLI::Run::Build::Watch::Reload::HTTP::Bind: bind the loopback listener
//!
//! ## Contract
//!
//! - `Fn(Port, Mounts, State, Acceptor) -> anyhow::Result<Server>`: binds the
//!   loopback listener and serves connections, TLS when an acceptor is given.
//! - The accept loop is one owned background task spawned through
//!   `Hosted::Execution::Spawn::Owned`; each accepted connection takes one
//!   Normal-lane permit through `Hosted::Execution::Spawn::Detached`. A
//!   connection accepted while the lane is saturated is refused (its future and
//!   stream are dropped) instead of spawning an unbounded task.
//!
//! ## Limits
//!
//! - A failed accept is skipped; the loop keeps listening.
//! - The connection bound is the process-wide Normal lane capacity
//!   (`LAND_REACTOR_LANES_NORMAL_CAPACITY`, default 128); a saturated lane
//!   drops excess loopback connections.

/// Bind the loopback listener and serve connections, TLS when an acceptor is
/// given.
pub(crate) async fn Fn(
	Port: u16,

	Mounts: Vec<Mount_Entry>,

	State: Arc<Mutex<State>>,

	Acceptor: Option<TlsAcceptor>,
) -> anyhow::Result<Server> {
	let Listener = TcpListener::bind(("127.0.0.1", Port)).await?;

	let Bound = Listener.local_addr()?.port();

	let (Sender, _) = broadcast::channel::<()>(16);

	let Handle = Sender.clone();

	let Mounted = Arc::new(Mounts);

	let Serve_Mounts = Mounted.clone();

	let Serve_State = State.clone();

	let TLS = Acceptor.is_some();

	let _Accept = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			loop {
				let Ok((mut Stream, _)) = Listener.accept().await else {
					continue;
				};

				let Sender = Handle.clone();

				let Mounts = Serve_Mounts.clone();

				let State = Serve_State.clone();

				let Acceptor = Acceptor.clone();

				// One bounded Normal-lane permit per live connection: when the
				// lane is saturated the connection future is dropped (closing
				// the stream) instead of spawning unbounded tasks.
				let _ = Hosted::Execution::Spawn::Detached(
					Hosted::Execution::Lane::ExecutionLane::Normal,
					async move {
						match Acceptor {
							Some(Acceptor) => {
								let Ok(mut TLS_Stream) =
									Acceptor.accept(Stream).await
								else {
									return;
								};

								let _ = Serve::Fn(
									&mut TLS_Stream,
									Bound,
									Sender,
									&Mounts,
									&State,
								)
								.await;
							},

							None => {
								let _ = Serve::Fn(
									&mut Stream,
									Bound,
									Sender,
									&Mounts,
									&State,
								)
								.await;
							},
						}
					},
				);
			}
		},
	)
	.map_err(|_| {
		anyhow::anyhow!("watch reload HTTP server requires a Tokio runtime")
	})?;

	Ok(Server { Port: Bound, Sender, Mounts: Mounted, State, TLS })
}

use std::sync::{Arc, Mutex};

use tokio::{net::TcpListener, sync::broadcast};
use tokio_rustls::TlsAcceptor;

use super::{
	super::Session::{
		Server::SessionServer as Server,
		State::SessionStateRow as State,
	},
	Serve,
};
use crate::CLI::Run::Build::Watch::Mount::WatchMount as Mount_Entry;
