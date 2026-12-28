// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/TelemetryService.ts: the Mountain-forwarding telemetry service.
 *
 * @module Substitute/Provider/TelemetryService
 *
 * ## Contract
 *
 * - Compiled by `Configuration/Build.rs` `Scripts()` to
 *   `OUT_DIR/Substitute/Provider/TelemetryService.js` and written by
 *   `Substitute::Install` to `vs/platform/telemetry/common/CELTelemetryService.js`.
 * - Extends the upstream `TelemetryService` copied beside it as
 *   `CELNativeTelemetryService.js`, so upstream owns the configuration schema
 *   registration, the constructor fields and PII pattern construction, the
 *   session/machine ids, the `telemetryLevel`/`sendErrorTelemetry`/
 *   `msftInternal` getters, `setExperimentProperty`/`setCommonProperty`, the
 *   `_log` level and metered-connection gates, `dispose`, and the
 *   `publicLog`/`publicLog2`/`publicLogError`/`publicLogError2` surface.
 * - Overrides only Land's host seam:
 *   - `constructor`: keeps the upstream constructor but passes
 *     `waitForExperimentProperties: false` and a `TelemetryLevel.NONE` fallback
 *     when no configuration service is supplied, preserving Land's immediate
 *     send and no-throw behaviour;
 *   - `_updateTelemetryLevel`: `productService.enableTelemetry === false`
 *     forces `TelemetryLevel.NONE` (consent off) before delegating upstream;
 *   - `_doLog`: merges experiment properties, cleans PII, merges common
 *     properties, tags error events with `isError`, and forwards to Mountain's
 *     `customEndpointTelemetry:publicLog` or
 *     `customEndpointTelemetry:publicLogError` instead of upstream appenders;
 *   - `static createWithLevel`: constructs this subclass so callers receive the
 *     Mountain-forwarding instance.
 * - When the Mountain host invoke is not installed (browser unit tests, Node
 *   CLI, or any non-hosted consumer), every override delegates to the upstream
 *   `TelemetryService` implementation: the caller's config (including
 *   `waitForExperimentProperties` and fixed levels), appenders, PII cleaning,
 *   and error propagation are unchanged from upstream.
 * - `MUST` no-op when telemetry is disabled: `productService.enableTelemetry`
 *   is `false`, the configuration level is `off`, or the event level is below
 *   the configured level (mechanism: upstream `_updateTelemetryLevel` and
 *   `_log` plus the consent-off override).
 * - `MUST NOT` throw out of a telemetry call: a missing host invoke or a
 *   rejected call is swallowed (mechanism: `Forward` try/catch).
 * - Carries the `LAND_SUBSTITUTE_TELEMETRY` legal-comment marker for
 *   idempotent placement.
 *
 * ## Limits
 *
 * - Appenders supplied in `config.appenders` are not called: the upstream
 *   1DS appender is deliberately bypassed and Mountain is the one sink. This
 *   applies only while the Land host invoke is installed; without it the
 *   upstream appenders receive every event.
 * - Error telemetry is only forwarded when the upstream `sendErrorTelemetry`
 *   gate is set; the metered-connection gate is upstream's `_log` check.
 * - Common properties and experiment properties are merged and PII paths are
 *   cleaned locally before forwarding; the payload is otherwise the caller's.
 */

/*! LAND_SUBSTITUTE_TELEMETRY */
import { IConfigurationService } from "../../configuration/common/configuration.js";

import { IProductService } from "../../product/common/productService.js";

import { TelemetryLevel } from "./telemetry.js";

import { cleanData } from "./telemetryUtils.js";

import { TelemetryService as NativeTelemetryService } from "./CELNativeTelemetryService.js";

function _decorateParam(paramIndex, decorator) {

	return function (target, key) {
		decorator(target, key, paramIndex);
	};
}

function _decorate(decorators, target, key, desc) {

	const Count = arguments.length;

	let Result =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(target, key))

				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(decorators, target, key, desc);
	} else {
		let Applied;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? Each(Result)
						: Count > 3
							? Each(target, key, Result)
							: Each(target, key)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(target, key, Result);
	}

	return Result;
}

/** The host invoke function installed by the route's bridge, or `undefined` before install. */
const FindInvoke = () => {

	const Land = globalThis;

	const Host = Land.__LAND_HOST__;

	if (Host && typeof Host.Invoke === "function") {
		return Host.Invoke;
	}

	return typeof Land.__LAND_HOST_INVOKE__ === "function"
		? Land.__LAND_HOST_INVOKE__
		: undefined;
};

/** Whether the Mountain host invoke is installed (Land runtime). */
const HasHostInvoke = () => typeof FindInvoke() === "function";

/** Fire one Mountain telemetry call; a missing host or a rejection is ignored. */
const Forward = (Method, EventName, Data) => {

	try {
		const Invoke = FindInvoke();

		if (!Invoke) return;

		const Result = Invoke("MountainIPCInvoke", {
			method: Method,
			params: [EventName, Data ?? {}],
		});

		if (Result && typeof Result.catch === "function") {
			Result.catch(() => {});
		}
	} catch {
		// Telemetry must never surface a host failure into the workbench.
	}
};

var _TelemetryService;

let TelemetryService = class TelemetryService extends NativeTelemetryService {

	static {
		_TelemetryService = this;
	}

	static createWithLevel(config, productService) {
		return new _TelemetryService(config, undefined, productService);
	}

	constructor(config, configurationService, productService) {
		const Hosted = HasHostInvoke();

		super(
			Hosted
				? {
						...config,
						// Land sends immediately and never buffers startup events.
						waitForExperimentProperties: false,
						// Land falls back to NONE instead of throwing without a
						// configuration service.
						telemetryLevel:
							config.telemetryLevel !== undefined
								? config.telemetryLevel
								: configurationService
									? undefined
									: TelemetryLevel.NONE,
					}
				: config,

			configurationService,

			productService,
		);
	}

	_updateTelemetryLevel(level) {
		if (
			HasHostInvoke() &&
			this._productService?.enableTelemetry === false
		) {
			this._telemetryLevel = TelemetryLevel.NONE;

			return;
		}

		super._updateTelemetryLevel(level);

		// Upstream stores the collectable error flag as-is; Land's previous
		// provider kept it a strict boolean.
		this._sendErrorTelemetry = !!this._sendErrorTelemetry;
	}

	_doLog(eventName, eventLevel, data) {
		if (!HasHostInvoke()) {
			return super._doLog(eventName, eventLevel, data);
		}

		let Payload = {
			...(data ?? {}),

			...this._experimentProperties,
		};

		Payload = cleanData(
			Payload,

			this._cleanupPatterns,

			this._relativePathRootPatterns,

			this._userContentRootPatterns,
		);

		Payload = { ...Payload, ...this._commonProperties };

		if (eventLevel === TelemetryLevel.ERROR) {
			Payload = { ...Payload, isError: true };
		}

		Forward(
			eventLevel === TelemetryLevel.ERROR
				? "customEndpointTelemetry:publicLogError"
				: "customEndpointTelemetry:publicLog",

			eventName,

			Payload,
		);
	}
};

TelemetryService = _decorate(
	[
		_decorateParam(1, IConfigurationService),

		_decorateParam(2, IProductService),
	],

	TelemetryService,
);

export { TelemetryService };
