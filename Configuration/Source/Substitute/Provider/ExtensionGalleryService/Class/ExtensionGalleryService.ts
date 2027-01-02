// @ts-nocheck
/**
 * # Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService/Class/ExtensionGalleryService.ts: the storage-backed Mountain extension gallery service class and its decorator wiring.
 *
 * @module Substitute/Provider/ExtensionGalleryService/Class/ExtensionGalleryService
 */

import { IConfigurationService } from "../../../../configuration/common/configuration.js";

import { IEnvironmentService } from "../../../../environment/common/environment.js";

import { IFileService } from "../../../../files/common/files.js";

import { ILogService } from "../../../../log/common/log.js";

import { IProductService } from "../../../../product/common/productService.js";

import { IRequestService } from "../../../../request/common/request.js";

import { IStorageService } from "../../../../storage/common/storage.js";

import { ITelemetryService } from "../../../../telemetry/common/telemetry.js";

import { IExtensionGalleryManifestService } from "../../extensionGalleryManifest.js";

import { IAllowedExtensionsService } from "../../extensionManagement.js";

import Decorate from "../Function/Decorator/Decorate.js";

import DecorateParameter from "../Function/Decorator/DecorateParameter.js";

import AbstractExtensionGalleryService from "./AbstractExtensionGalleryService.js";

let ExtensionGalleryService = class ExtensionGalleryService extends AbstractExtensionGalleryService {
	constructor(
		storageService,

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
			storageService,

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

ExtensionGalleryService = _decorate(
	[
		_decorateParam(0, IStorageService),

		_decorateParam(1, IRequestService),

		_decorateParam(2, ILogService),

		_decorateParam(3, IEnvironmentService),

		_decorateParam(4, ITelemetryService),

		_decorateParam(5, IFileService),

		_decorateParam(6, IProductService),

		_decorateParam(7, IConfigurationService),

		_decorateParam(8, IAllowedExtensionsService),

		_decorateParam(9, IExtensionGalleryManifestService),
	],

	ExtensionGalleryService,
);

export default ExtensionGalleryService;
