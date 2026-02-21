# Release Scripts

## release.nu

Creates a date version, updates crate versions, runs tests, commits, and tags.

```
nu scripts/release.nu
```

Or provide a version:

```
nu scripts/release.nu 2026.02.21
```

After tagging:

```
git push --tags
```
