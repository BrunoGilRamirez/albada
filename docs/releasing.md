# Release and Tagging Guide

This guide describes the practical release process for the Albada maintainer.
Commands are examples for PowerShell. They are instructional; do not run them
against a release until the version, tests, and release notes have been
reviewed.

## The four Git concepts

- **Push:** sends commits from a local branch to GitHub.
- **Pull Request:** asks to review and merge a branch into `main`.
- **Tag:** a named pointer to one exact commit, such as `v0.2.0`.
- **GitHub Release:** the public distribution page associated with a tag. It
  contains release notes and installer assets.

The application is not released merely because code was pushed or merged.

## Start work

```powershell
git switch main
git pull --ff-only origin main
git switch -c feature/windows-startup
```

Work normally, then inspect and commit the change:

```powershell
git status
git diff
git add -- path/to/changed-file.ts path/to/changed-test.ts
git commit -m "Add configurable Windows startup"
git push -u origin feature/windows-startup
```

Open a Pull Request from the branch to `main`. CI should run on the Pull Request
and again after it is merged.

## Prepare a release

After the relevant changes are merged:

1. Choose the next version using [the versioning policy](./versioning.md).
2. Update the manifests and release notes in a dedicated branch, for example
   `release/0.2.0` when a stabilization branch is useful.
3. Run the complete local quality gates.
4. Merge the version and release-note change into `main`.
5. Create the tag from the final `main` commit.

Example version update checks:

```powershell
Get-Content package.json
Get-Content src-tauri/tauri.conf.json
git diff --check
```

## Create and inspect a tag

Create an annotated tag. The `v` is a GitHub naming convention; the SemVer
value is `0.2.0` and the tag is named `v0.2.0`.

```powershell
git switch main
git pull --ff-only origin main
git tag -a v0.2.0 -m "Release Albada 0.2.0"
git show v0.2.0
git push origin v0.2.0
```

Pushing the tag starts the repository's Windows release workflow because
`.github/workflows/windows-alpha.yml` listens for tags matching `v*`. That
workflow checks out the tagged commit, runs the quality gates, builds the MSI
and NSIS installers, and creates a draft GitHub Release.

Do not move, reuse, or rewrite a published release tag. If a mistake is found,
fix the source and publish a new patch version, such as `0.2.1`.

Useful inspection commands:

```powershell
git tag --list --sort=-version:refname
git ls-remote --tags origin
git log --oneline --decorate -n 10
```

## Publish the GitHub Release

After the workflow succeeds:

1. Open the draft release on GitHub.
2. Confirm the tag, title, release notes, installer names, and known
   limitations.
3. Confirm whether the release should be marked as a pre-release in GitHub.
   The current `0.x.y` policy may use that flag while keeping the version
   string clean.
4. Publish the release.

The release should link to the matching versioned notes and include the exact
installers produced from the tagged commit. A failed tag workflow is not a
published release; fix the cause and use a new tag only when the intended
release commit has changed.

## Recovery commands

Inspect before changing anything:

```powershell
git tag --list
git show-ref --tags
```

Deleting a local tag is reversible only if the tag has not been published:

```powershell
git tag -d v0.2.0
```

Do not delete or force-update a tag attached to a public GitHub Release. Treat
published tags and release assets as immutable; create a new version instead.
