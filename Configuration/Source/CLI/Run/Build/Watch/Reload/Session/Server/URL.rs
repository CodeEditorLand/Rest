//! # CLI::Run::Build::Watch::Reload::Session::Server::URL: the endpoint URL
//!
//! ## Contract
//!
//! - `URL(&self) -> String`: `https://127.0.0.1:<Port>` for the TLS server, `http://127.0.0.1:<Port>`
//!   otherwise.
//!
//! ## Limits
//!
//! - Loopback only.

impl Server {

	/// The endpoint URL a page's EventSource and the app load from.
	pub fn URL(&self) -> String {
		let Scheme = match self.TLS {
			true => "https",

			false => "http",
		};

		format!("{Scheme}://127.0.0.1:{}", self.Port)
	}
}

use super::SessionServer as Server;
