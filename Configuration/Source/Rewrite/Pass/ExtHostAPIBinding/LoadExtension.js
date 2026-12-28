		let ext = this._extensionPaths.findSubstr(parent);
		if (!ext && __landLoadingExtension) {
			ext = __landLoadingExtension;
			const root = __landPackageRoot(parent.fsPath);
			if (root) {
				__landAPIBoundPackages.add(root);
			}
		}
