# Branching Policy

Albada uses a lightweight short-lived-branch workflow. The repository does not
create a release for every push or every merge.

## Branch roles

- `main` is the integrated branch. It should stay buildable and pass the
  required quality checks.
- `feature/<short-description>` is for a new feature.
- `fix/<short-description>` is for a normal bug fix.
- `docs/<short-description>` is for documentation-only work.
- `release/<version>` is optional and should only be used when a release needs
  a short stabilization period.
- `hotfix/<short-description>` is optional for an urgent correction to an
  already published release.

Branch names and commit messages are written in English.

## Normal contribution flow

```text
feature/* or fix/* -> Pull Request -> main -> version tag -> GitHub Release
```

1. Start from an up-to-date `main`.
2. Create one short-lived branch for a coherent change.
3. Push commits to that branch as work progresses.
4. Open a Pull Request when the change is ready for review.
5. Let CI run the quality gates.
6. Merge the Pull Request only when the checks pass.
7. Delete the short-lived branch after merge.

Small documentation changes may be committed directly to `main` when that is
appropriate for the maintainer, but they still do not constitute a release.

## What a push means

A push updates a Git branch on the remote repository. It may be an in-progress
commit, a test adjustment, documentation, or a completed change. It does not
announce a user-facing application version.

A merge into `main` means that the change is integrated. It does not mean that
the change has been packaged or published to users.

A Git tag identifies the exact commit intended for a release. Only the tag
starts the release packaging workflow.
