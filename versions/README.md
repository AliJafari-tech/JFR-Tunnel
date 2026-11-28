# Source snapshots

Each `v<version>/source/` directory is the source tree for that release. New snapshots are created by `./release.sh` and are never overwritten; bump the package version before creating another release.

- `v0.1.0`: source at commit `916a35c`.
- `v0.2.0` and `v0.3.0`: source at their matching Git tags.
- `v0.4.0`: generated from its release working tree.
- `v0.5.0` and later: generated from each release working tree.
