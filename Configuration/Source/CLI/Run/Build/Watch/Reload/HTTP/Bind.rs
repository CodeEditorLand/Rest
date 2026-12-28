//! # CLI::Run::Build::Watch::Reload::HTTP::Bind: bind the loopback listener
//!
//! ## Contract
//!
//! - `Fn(Port, Mounts, State, Acceptor) -> anyhow::Result<Server>`: binds the
//!   loopback listener and serves connections, TLS when an acceptor is given.
//!
//! ## Limits
//!
//! - A failed accept is skipped; the loop keeps listening.

/// Bind the loopback listener and serve connections, TLS when an acceptor is
/// given.
pub(crate) async fn Fn(
	Port:u16,

	Mounts:Vec<Mount_Entry>,

	State:Arc<Mutex<State>>,

	Acceptor:Option<TlsAcceptor>,
) -> anyhow::Result<Server> {

	let Listener = TcpListener::bind(("127.0.0.1", Port)).await?;

	let Bound = Listener.local_addr()?.port();

	let (Sender, _) = broadcast::channel::<()>(16);

	let Handle = Sender.clone();

	let Mounted = Arc::new(Mounts);

	let Serve_Mounts = Mounted.clone();

	let Serve_State = State.clone();

	let TLS = Acceptor.is_some();

	tokio::spawn(async move {
		loop {
			let Ok((mut Stream, _)) = Listener.accept().await else {
				continue;
			};

			let Sender = Handle.clone();

			let Mounts = Serve_Mounts.clone();

			let State = Serve_State.clone();

			let Acceptor = Acceptor.clone();

			tokio::spawn(async move {
				match Acceptor {
					Some(Acceptor) => {
						let Ok(mut TLS_Stream) = Acceptor.accept(Stream).await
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
			});
		}
	});

	Ok(Server { Port:Bound, Sender, Mounts:Mounted, State, TLS })
}

use std::sync::{Arc, Mutex};

use tokio::{net::TcpListener, sync::broadcast};

use tokio_rustls::TlsAcceptor;

use super::{
	super::Session::{Server::Struct as Server, State::Struct as State},
	Serve,
};

use crate::CLI::Run::Build::Watch::Mount::Struct as Mount_Entry;
