//! # Reach::Explore::Classify::Is_Builtin: whether the module name is a Node builtin

/// True when the module name is a Node builtin.
pub fn Fn(Name:&str) -> bool {

	match Name {
		"assert" => true,

		"async_hooks" => true,

		"buffer" => true,

		"child_process" => true,

		"cluster" => true,

		"console" => true,

		"constants" => true,

		"crypto" => true,

		"dgram" => true,

		"dns" => true,

		"domain" => true,

		"events" => true,

		"fs" => true,

		"http" => true,

		"https" => true,

		"inspector" => true,

		"module" => true,

		"net" => true,

		"os" => true,

		"path" => true,

		"perf_hooks" => true,

		"process" => true,

		"punycode" => true,

		"querystring" => true,

		"readline" => true,

		"repl" => true,

		"stream" => true,

		"string_decoder" => true,

		"timers" => true,

		"tls" => true,

		"tty" => true,

		"url" => true,

		"util" => true,

		"v8" => true,

		"vm" => true,

		"wasi" => true,

		"worker_threads" => true,

		"zlib" => true,

		_ => false,
	}
}
