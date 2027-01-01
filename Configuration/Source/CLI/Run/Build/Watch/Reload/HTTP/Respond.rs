//! # CLI::Run::Build::Watch::Reload::HTTP::Respond: write one HTTP response
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Status>, <Content_Type>, <Body>)`: writes one HTTP/1.1
//!   response with the fixed no-store and cross-origin headers.
//!
//! ## Limits
//!
//! - Only 200, 404 and 405 have named reasons; any other status uses `OK`.

/// Write one HTTP response.
pub(super) async fn Fn<S: AsyncRead + AsyncWrite + Unpin>(
	Stream: &mut S,

	Status: u16,

	Content_Type: &str,

	Body: &[u8],
) -> std::io::Result<()> {
	let Reason = match Status {
		200 => "OK",

		404 => "Not Found",

		405 => "Method Not Allowed",

		_ => "OK",
	};

	Stream
		.write_all(
			format!(
				"HTTP/1.1 {Status} {Reason}\r\n\
		 Content-Type: {Content_Type}\r\n\
		 Content-Length: {}\r\n\
		 Cache-Control: no-store\r\n\
		 Access-Control-Allow-Origin: *\r\n\
		 Cross-Origin-Resource-Policy: cross-origin\r\n\
		 Connection: close\r\n\r\n",
				Body.len()
			)
			.as_bytes(),
		)
		.await?;

	Stream.write_all(Body).await?;

	Stream.flush().await
}

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
