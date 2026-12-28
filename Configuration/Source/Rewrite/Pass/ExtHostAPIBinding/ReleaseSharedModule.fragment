	_releaseApiBoundSharedModules() {
		const roots = takeApiBoundPackages();
		if (roots.length === 0) {
			return;
		}
		for (const file of Object.keys(require.cache)) {
			const normalized = file.replace(/\\/g, "/").toLowerCase();
			if (roots.some(root => normalized === root || normalized.startsWith(`${root}/`))) {
				delete require.cache[file];
			}
		}
	}
