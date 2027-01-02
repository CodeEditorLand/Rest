// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Class/ExtensionGalleryServiceWithNoStorageService.ts: the storage-less Mountain extension gallery service class and its decorator wiring.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Class/ExtensionGalleryServiceWithNoStorageService
 */

import { IConfigurationService } from "../../../../configuration/common/configuration.js";

import { IEnvironmentService } from "../../../../environment/common/environment.js";

import { IFileService } from "../../../../files/common/files.js";

import { ILogService } from "../../../../log/common/log.js";

import { IProductService } from "../../../../product/common/productService.js";

import { IRequestService } from "../../../../request/common/request.js";

import { ITelemetryService } from "../../../../telemetry/common/telemetry.js";

import { IExtensionGalleryManifestService } from "../../extensionGalleryManifest.js";

import { IAllowedExtensionsService } from "../../extensionManagement.js";

import Decorate from "../Function/Decorator/Decorate.js";

import DecorateParameter from "../Function/Decorator/DecorateParameter.js";

import AbstractExtensionGalleryService from "./AbstractExtensionGalleryService.js";

let ExtensionGalleryServiceWithNoStorageService = class ExtensionGalleryServiceWithNoStorageService extends AbstractExtensionGalleryService {
	constructor(
		requestService,

		logService,

		environmentService,

		telemetryService,

		fileService,

		productService,

		configurationService,

		allowedExtensionsService,

		extensionGalleryManifestService,
	) {
		super(
			undefined,

			requestService,

			logService,

			environmentService,

			telemetryService,

			fileService,

			productService,

			configurationService,

			allowedExtensionsService,

			extensionGalleryManifestService,
		);
	}
};

ExtensionGalleryServiceWithNoStorageService = _decorate(
	[
		_decorateParam(0, IRequestService),

		_decorateParam(1, ILogService),

		_decorateParam(2, IEnvironmentService),

		_decorateParam(3, ITelemetryService),

		_decorateParam(4, IFileService),

		_decorateParam(5, IProductService),

		_decorateParam(6, IConfigurationService),

		_decorateParam(7, IAllowedExtensionsService),

		_decorateParam(8, IExtensionGalleryManifestService),
	],

	ExtensionGalleryServiceWithNoStorageService,
);

export default ExtensionGalleryServiceWithNoStorageService;
