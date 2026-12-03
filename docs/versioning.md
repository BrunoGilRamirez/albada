# Versioning Policy

Albada uses Semantic Versioning (SemVer) with the format `MAJOR.MINOR.PATCH`.
The current public version is `0.1.0`.

## Product maturity and version numbers

Albada is in initial development, so it remains in the `0.x.y` range until the
core product behavior, local data model, upgrade path, and user experience are
stable enough to make a compatibility promise.

The `0` is sufficient to communicate that the product is still evolving. The
project does not require `-alpha` or `-beta` suffixes in its version strings.
Release notes and the GitHub Release status may describe a `0.x.y` release as
an early-alpha release. A pre-release suffix such as `0.2.0-alpha.1` is
reserved for multiple public builds of the same planned version.

## Increment rules

While Albada is below `1.0.0`:

- Increment `PATCH` for backward-compatible bug fixes and small internal
  corrections: `0.1.0` -> `0.1.1`.
- Increment `MINOR` for a coherent user-facing feature or behavior change:
  `0.1.0` -> `0.2.0`.
- Do not increment `MAJOR` for normal pre-1.0 product evolution. Reserve
  `1.0.0` for the first deliberate stable compatibility commitment.

Examples:

| Change | Version |
| --- | --- |
| Fix a crash without changing the feature set | `0.1.1` |
| Add configurable Windows startup and improve notification handling | `0.2.0` |
| Publish another correction on that release line | `0.2.1` |
| Explicitly publish an unstable preview build | `0.3.0-alpha.1` |

Versions such as `0.10.0`, `0.20.0`, and `0.35.0` are valid SemVer versions,
but the project should not use the version as a phase counter. Product phases
belong in the roadmap; versions should describe the changes included in each
release. A SemVer version has three numeric components, so use `0.20.0`, not
`0.20`.

## Version sources

The application version must stay synchronized in all packaging manifests that
declare it, currently:

- `package.json`
- `src-tauri/tauri.conf.json`

The version in a release tag, for example `v0.2.0`, must match the application
version without the leading `v`.

Database migration numbers are separate from application versions. A release
such as Albada `0.2.0` may contain migration `002`; migration files remain
forward-only and must never be renamed or rewritten after release.
