use anyhow::Result;

#[derive(Default)]
pub(crate) struct PackageMap {
    packages: Vec<PackageEntry>,
}

struct PackageEntry {
    name: String,
    root: camino::Utf8PathBuf,
}

impl PackageMap {
    pub(crate) fn package_for_paths(&self, paths: &[std::path::PathBuf]) -> Option<String> {
        let mut best: Option<&PackageEntry> = None;
        for path in paths {
            if let Some(path_str) = path.to_str() {
                let path_utf8 = camino::Utf8Path::new(path_str);
                for pkg in &self.packages {
                    if path_utf8.starts_with(&pkg.root) {
                        if best
                            .as_ref()
                            .map(|entry| pkg.root.as_str().len() > entry.root.as_str().len())
                            .unwrap_or(true)
                        {
                            best = Some(pkg);
                        }
                    }
                }
            }
        }
        best.map(|entry| entry.name.clone())
    }
}

pub(crate) fn build_package_map() -> Result<PackageMap> {
    let metadata = cargo_metadata::MetadataCommand::new().exec()?;
    let mut entries = Vec::new();
    for pkg in metadata.packages {
        if let Some(root) = pkg.manifest_path.parent() {
            entries.push(PackageEntry {
                name: pkg.name,
                root: root.to_path_buf(),
            });
        }
    }
    Ok(PackageMap { packages: entries })
}

#[cfg(test)]
mod tests {
    use super::PackageMap;
    use camino::Utf8PathBuf;

    #[test]
    fn selects_longest_matching_package_root() {
        let mut map = PackageMap::default();
        map.packages = vec![
            super::PackageEntry {
                name: "root".to_string(),
                root: Utf8PathBuf::from("/repo"),
            },
            super::PackageEntry {
                name: "nested".to_string(),
                root: Utf8PathBuf::from("/repo/crates/nested"),
            },
        ];

        let paths = vec![std::path::PathBuf::from("/repo/crates/nested/src/lib.rs")];
        let hit = map.package_for_paths(&paths);
        assert_eq!(hit, Some("nested".to_string()));
    }

    #[test]
    fn returns_none_when_no_match() {
        let map = PackageMap::default();
        let paths = vec![std::path::PathBuf::from("/other/src/lib.rs")];
        assert!(map.package_for_paths(&paths).is_none());
    }
}
