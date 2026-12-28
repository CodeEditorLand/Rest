			} else {
				this._releaseApiBoundSharedModules();
				setLoadingExtension(extension ?? undefined);
				try {
					r = require(module.fsPath);
				} finally {
					setLoadingExtension(undefined);
				}
			}
