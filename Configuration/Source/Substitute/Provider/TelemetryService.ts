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
 * - Exports `TelemetryService`, a drop-in replacement for the upstream
 *   `vs/platform/telemetry/common/telemetryService.js` class: the same
 *   constructor `(config, configurationService, productService)`, the same
 *   getters (`sessionId`, `machineId`, `sqmId`, `devDeviceId`,
 *   `firstSessionDate`, `msftInternal`, `sendErrorTelemetry`, `telemetryLevel`)
 *   and the same methods (`publicLog`, `publicLog2`, `publicLogError`,
 *   `publicLogError2`, `setExperimentProperty`, `setCommonProperty`,
 *   `dispose`, static `createWithLevel`).
 * - Registers the `telemetry.telemetryLevel`, `telemetry.feedback.enabled`
 *   and `telemetry.enableTelemetry` configuration schema, which the upstream
 *   module also registers as a side effect.
 * - `MUST` no-op when telemetry is disabled: `productService.enableTelemetry`
 *   is `false`, the configuration level is `off`, or the event level is below
 *   the configured level (mechanism: `_updateTelemetryLevel` / `_log`).
 * - `MUST` forward enabled usage events to Mountain's
 *   `customEndpointTelemetry:publicLog` and error events to
 *   `customEndpointTelemetry:publicLogError` through `MountainIPCInvoke`
 *   (the same wire `Wind/Source/IPC/Channel.ts` declares). Mountain's
 *   `Telemetry::Route` logs the event and its IPC dispatch emits an OTLP span
 *   when the dev-only OTLP opt-in is active.
 * - `MUST NOT` throw out of a telemetry call: a missing host invoke or a
 *   rejected call is swallowed (mechanism: `Forward` try/catch).
 * - Carries the `LAND_SUBSTITUTE_TELEMETRY` legal-comment marker for
 *   idempotent placement.
 *
 * ## Limits
 *
 * - Appenders supplied in `config.appenders` are not called: the upstream
 *   1DS appender is deliberately bypassed and Mountain is the one sink.
 * - Error telemetry is only forwarded when `config.sendErrorTelemetry` is set;
 *   the metered-connection gate is honoured only when the caller supplies the
 *   service in `config.meteredConnectionService`.
 * - Common properties and experiment properties are merged and PII paths are
 *   cleaned locally before forwarding; the payload is otherwise the caller's.
 */

/*! LAND_SUBSTITUTE_TELEMETRY */
import { DisposableStore } from "../../../base/common/lifecycle.js";

import { PolicyCategory } from "../../../base/common/policy.js";

import { escapeRegExpCharacters } from "../../../base/common/strings.js";

import { localize } from "../../../nls.js";

import { IConfigurationService } from "../../configuration/common/configuration.js";

import {
	ConfigurationScope,
	Extensions,
} from "../../configuration/common/configurationRegistry.js";

import { IProductService } from "../../product/common/productService.js";

import { Registry } from "../../registry/common/platform.js";

import {
	TelemetryConfiguration,
	TelemetryLevel,
	TELEMETRY_CRASH_REPORTER_SETTING_ID,
	TELEMETRY_OLD_SETTING_ID,
	TELEMETRY_SECTION_ID,
	TELEMETRY_SETTING_ID,
} from "./telemetry.js";

import {
	cleanData,
	getTelemetryLevel,
	TelemetryTrustedValue,
} from "./telemetryUtils.js";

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

/** The host invoke function, or `undefined` outside the Land shell. */
const FindInvoke = () => {
	const Land = globalThis;

	if (typeof Land.__LAND_HOST_INVOKE__ === "function") {
		return Land.__LAND_HOST_INVOKE__;
	}

	const Invoke =
		Land.__TAURI_INTERNALS__?.invoke ??
		Land.__TAURI__?.core?.invoke ??
		Land.__TAURI__?.invoke ??
		Land.TAURI?.invoke;

	return typeof Invoke === "function" ? Invoke : undefined;
};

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

const configurationRegistry = Registry.as(Extensions.Configuration);

configurationRegistry.registerConfiguration({
	id: TELEMETRY_SECTION_ID,
	order: 1,
	properties: {
		[TELEMETRY_SETTING_ID]: {
			default: TelemetryConfiguration.ON,
			enum: [
				TelemetryConfiguration.ON,
				TelemetryConfiguration.ERROR,
				TelemetryConfiguration.CRASH,
				TelemetryConfiguration.OFF,
			],
			enumDescriptions: [
				localize(
					"telemetry.telemetryLevel.default",

					"Sends usage data, errors, and crash reports.",
				),
				localize(
					"telemetry.telemetryLevel.error",

					"Sends general error telemetry and crash reports.",
				),
				localize(
					"telemetry.telemetryLevel.crash",

					"Sends OS level crash reports.",
				),
				localize(
					"telemetry.telemetryLevel.off",

					"Disables all product telemetry.",
				),
			],
			policy: {
				category: PolicyCategory.Telemetry,
				minimumVersion: "1.99",
				name: "TelemetryLevel",
			},
			restricted: true,
			scope: ConfigurationScope.APPLICATION,
			tags: ["usesOnlineServices", "telemetry"],
			type: "string",
		},
		"telemetry.feedback.enabled": {
			default: true,
			description: localize(
				"telemetry.feedback.enabled",

				"Enable feedback mechanisms such as the issue reporter, surveys, and other feedback options.",
			),
			policy: {
				category: PolicyCategory.Telemetry,
				minimumVersion: "1.99",
				name: "EnableFeedback",
			},
			type: "boolean",
		},
		[TELEMETRY_OLD_SETTING_ID]: {
			default: true,
			description: localize(
				"telemetry.enableTelemetry",

				"Enable diagnostic data to be collected.",
			),
			restricted: true,
			scope: ConfigurationScope.APPLICATION,
			tags: ["usesOnlineServices", "telemetry"],
			type: "boolean",
		},
	},
	title: localize("telemetryConfigurationTitle", "Telemetry"),
	type: "object",
});

var _TelemetryService;

let TelemetryService = class TelemetryService {
	static {
		_TelemetryService = this;
	}

	static {
		this.IDLE_START_EVENT_NAME = "UserIdleStart";
	}

	static {
		this.IDLE_STOP_EVENT_NAME = "UserIdleStop";
	}

	static {
		this.BUFFER_FLUSH_TIMEOUT = 1e4;
	}

	static {
		this.MAX_BUFFER_SIZE = 1e3;
	}

	static createWithLevel(config, productService) {
		return new _TelemetryService(config, undefined, productService);
	}

	constructor(config, configurationService, productService) {
		this._productService = productService;

		this._configurationService = configurationService;

		this._commonProperties = config.commonProperties ?? Object.create(null);

		this._experimentProperties = {};

		this._appenders = config.appenders ?? [];

		this._disposables = new DisposableStore();

		this._cleanupPatterns = [];

		this._relativePathRootPatterns = [];

		this._userContentRootPatterns = [];

		this.sessionId = this._commonProperties["sessionID"];

		this.machineId = this._commonProperties["common.machineId"];

		this.sqmId = this._commonProperties["common.sqmId"];

		this.devDeviceId = this._commonProperties["common.devDeviceId"];

		this.firstSessionDate =
			this._commonProperties["common.firstSessionDate"];

		this._piiPaths = config.piiPaths ?? [];

		this._telemetryLevel = TelemetryLevel.NONE;

		this._sendErrorTelemetry = !!config.sendErrorTelemetry;

		this._meteredConnectionService = config.meteredConnectionService;

		const AppResourcesPattern =
			/(vscode-)?file:\/\/.*?\/resources\/app\//gi;

		this._cleanupPatterns = [AppResourcesPattern];

		this._relativePathRootPatterns = [AppResourcesPattern];

		const UserContentPaths = new Set(config.userContentPaths ?? []);

		for (const PiiPath of new Set([
			...this._piiPaths,
			...UserContentPaths,
		])) {
			const Patterns = [
				new RegExp(escapeRegExpCharacters(PiiPath), "gi"),
			];

			if (PiiPath.indexOf("\\") >= 0) {
				Patterns.push(
					new RegExp(
						escapeRegExpCharacters(PiiPath.replace(/\\/g, "/")),

						"gi",
					),
				);
			}

			this._cleanupPatterns.push(...Patterns);

			if (UserContentPaths.has(PiiPath)) {
				this._userContentRootPatterns.push(...Patterns);
			} else {
				this._relativePathRootPatterns.push(...Patterns);
			}
		}

		const Level =
			config.telemetryLevel !== undefined
				? config.telemetryLevel
				: configurationService
					? getTelemetryLevel(configurationService)
					: TelemetryLevel.NONE;

		this._updateTelemetryLevel(Level);

		if (config.telemetryLevel === undefined && configurationService) {
			this._disposables.add(
				configurationService.onDidChangeConfiguration((Event) => {
					const AffectsTelemetryConfig =
						Event.affectsConfiguration(TELEMETRY_SETTING_ID) ||
						Event.affectsConfiguration(TELEMETRY_OLD_SETTING_ID) ||
						Event.affectsConfiguration(
							TELEMETRY_CRASH_REPORTER_SETTING_ID,
						);

					if (AffectsTelemetryConfig) {
						this._updateTelemetryLevel(
							getTelemetryLevel(configurationService),
						);
					}
				}),
			);
		}
	}

	setExperimentProperty(name, value) {
		this._experimentProperties[name] = new TelemetryTrustedValue(value);
	}

	setCommonProperty(name, value) {
		if (value === undefined) {
			delete this._commonProperties[name];
		} else {
			this._commonProperties[name] = value;
		}
	}

	_updateTelemetryLevel(level) {
		if (this._productService?.enableTelemetry === false) {
			this._telemetryLevel = TelemetryLevel.NONE;

			return;
		}

		const CollectableTelemetry =
			this._productService?.enabledTelemetryLevels;

		if (CollectableTelemetry) {
			this._sendErrorTelemetry =
				this._sendErrorTelemetry && !!CollectableTelemetry.error;

			const MaxCollectableTelemetryLevel = CollectableTelemetry.usage
				? TelemetryLevel.USAGE
				: CollectableTelemetry.error
					? TelemetryLevel.ERROR
					: TelemetryLevel.NONE;

			level = Math.min(level, MaxCollectableTelemetryLevel);
		}

		this._telemetryLevel = level;
	}

	get msftInternal() {
		return this._commonProperties["common.msftInternal"];
	}

	get sendErrorTelemetry() {
		return this._sendErrorTelemetry;
	}

	get telemetryLevel() {
		return this._telemetryLevel;
	}

	dispose() {
		this._disposables.dispose();
	}

	_log(eventName, eventLevel, data) {
		if (this._telemetryLevel < eventLevel) {
			return;
		}

		if (this._meteredConnectionService?.isConnectionMetered) {
			return;
		}

		this._doLog(eventName, eventLevel, data);
	}

	_doLog(eventName, eventLevel, data) {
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

	publicLog(eventName, data) {
		this._log(eventName, TelemetryLevel.USAGE, data);
	}

	publicLog2(eventName, data) {
		this.publicLog(eventName, data);
	}

	publicLogError(errorEventName, data) {
		if (!this._sendErrorTelemetry) {
			return;
		}

		this._log(errorEventName, TelemetryLevel.ERROR, data);
	}

	publicLogError2(eventName, data) {
		this.publicLogError(eventName, data);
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
