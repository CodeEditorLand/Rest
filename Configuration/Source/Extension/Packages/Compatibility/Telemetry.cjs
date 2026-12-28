'use strict';

// Compatibility facade over the installed @vscode/extension-telemetry 0.9.x
// CommonJS implementation. The upstream github built-in imports the named
// TelemetryReporter export introduced in 1.x, while the other built-ins still
// require the 0.9.x default export. Both shapes expose the same real reporter
// class; no telemetry event or authentication call is simulated here.
const Real = require('./vendor');

const TelemetryReporter =
	Real.TelemetryReporter || Real.default || Real;

if (typeof TelemetryReporter !== 'function') {
	throw new TypeError(
		'@vscode/extension-telemetry compatibility facade: the vendored package exposes no TelemetryReporter constructor',
	);
}

exports.TelemetryReporter = TelemetryReporter;
exports.default = TelemetryReporter;
