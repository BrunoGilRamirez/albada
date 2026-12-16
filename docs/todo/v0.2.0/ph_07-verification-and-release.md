# PH 7 — Verification and Release

## Objective

Verify the integrated 0.2.0 candidate from a clean checkout, prove both bundled Windows installers against clean and upgraded synthetic workspaces, verify a signed Android build on phones and tablets, and prepare the release for maintainer approval.

## Starting point

Use `docs/setup.md`, `docs/versioning.md`, `docs/releasing.md`,
`.github/workflows/ci.yml` and `.github/workflows/windows-alpha.yml`.
Start with PH 1–6, PH 8, PH 9 and [Android PH 1–5](../features/android-optimization/README.md) verified. If Collections remains pending, only the owner
may alter the release scope. Use disposable Windows snapshots and synthetic
data throughout.

## Agent routing

| Subphase | Role |
| --- | --- |
| 7.1 Select and verify the candidate | L0 |
| 7.2 Run automated gates | L0 |
| 7.3 Upgrade and data continuity | L2 |
| 7.4 Bundle build and artifact evidence | L0 |
| 7.5 Packaged acceptance matrix | L0 |
| 7.6 Synchronize release metadata | L1 |
| 7.7 Publication approval and final record | L0 |

## 7.1 — Select and verify the candidate

**Objective.** Identify exactly which source, fixtures and prerequisites will be tested.

- [ ] **P0** Verify the version index shows all implemented features complete
  and both spelling and startup have packaged evidence.
  - Review PH 6's approval and scope in the dated changelog.
  - Trace each accepted PR to the candidate commit.
  - Verify CI status for that commit on the intended integration branch.
- [ ] **P0** Start from a clean checkout of the candidate branch or commit.
  Use the following read-only checks before building.

  ```powershell
  git status --short --branch
  git rev-parse HEAD
  git diff --check
  node --version
  npm --version
  rustc --version
  cargo --version
  ```

  - Record commit, platform and runtime versions in the evidence entry.
  - Use the Node major version and Rust target used by CI unless a test
    intentionally covers a different supported environment.
  - Verify the checkout uses the locked dependencies.
- [ ] **P0** Prepare one machine snapshot per installer variant.
  - Prepare one clean app-data snapshot and one synthetic 0.1.1 fixture for each.
  - Perform install/upgrade tests as the designated Windows test user.
  - Keep any personal app installation and data outside the harness.
  - Use a second Windows user for the account-scope startup smoke only.

**Done when** the specific candidate, environments and test data are traceable.

## 7.2 — Run automated gates

**Objective.** Verify the frontend, Rust, migrations and synthetic user journey.

- [ ] **P0** Run the frontend sequence from the repo root and record exit
  codes. A failed gate stays open until a fix is verified on the new candidate.

  ```powershell
  npm ci
  npm run typecheck
  npm run lint
  npm run format:check
  npm run test
  npm run build
  npm run rust:fmt:check
  npm run rust:clippy
  cargo test --manifest-path src-tauri/Cargo.toml --locked
  npm run test:e2e
  ```

  - When the Playwright browser is absent, provision its documented
    Chromium version in the test environment and re-run the command.
  - Playwright uses a synthetic Tauri IPC mock. Treat it as UI evidence.
    Verify COM, native clipboard, notification actions and installer
    lifecycle through the installed Windows case.
- [ ] **P0** Run `node scripts/validate-legacy-fixtures.mjs` before import checks.
  - Verify any new synthetic fixtures use fabricated titles and paths.
  - Confirm generated reports, databases and backup ZIPs remain outside Git.
- [ ] **P1** Compare results with `ci.yml`.
  - Record any whole-repo format failure outside the candidate's change set
    and the focused check for actual changed files. Keep the original output.
  - If any prerequisite is unavailable, record the command, reason and
    environment where it must be completed.

**Done when** every applicable gate has actual evidence or an explicitly outstanding check.

## 7.3 — Upgrade and data continuity

**Objective.** Prove the public SQLite lineage preserves existing user state.

- [ ] **P0** Create a synthetic prior-version DB from installed `0.1.1`
  or the canonical 001 migration with native test builders.
  - Seed a journal entry with accented text and Markdown fences.
  - Seed one therapy collection with open and archived records, a task link
    and a reviewed legacy-import provenance row.
  - Seed an independent task, a parent/child project and a dated block series.
  - Seed scheduled and terminal notification rows and workspace preferences.
  - Capture expected IDs, references, timestamps and export bytes before upgrade.
- [ ] **P0** Open the copied prior-version DB using the candidate DLL/app.
  Run the same upgrade twice on independent copies and reopen one twice.
  Use a Rust integration fixture for these read-only verifier queries.

  ```sql
  PRAGMA foreign_key_check;
  PRAGMA quick_check;
  SELECT version, name FROM _migrations ORDER BY version;
  ```

  - Expect no foreign-key violations, `quick_check = ok` and one row
    per applied migration in contiguous ascending order.
  - Check that root 001 bytes are untouched. Archived scripts stay excluded.
  - Verify structural state and original user-authored bytes rather than
    a binary equality of upgraded databases.
- [ ] **P0** Exercise backup validate and restore using the supported
  0.1.1 fixture and the final candidate.
  - Validate checksum before restore. Verify opening twice is stable.
  - Compare the restored data and verify auto-start preference is independent.
  - Test a failing migration against a disposable copy and confirm the
    transaction does not leave a half-applied schema or a new migration row.
- [ ] **P0** Verify no therapy content is included in generic project exports,
  deadline toasts, Analytics or general views. Use synthetic markers.
  - Run the approved Collections migration/export cases from PH 6.
  - Verify explicit therapy selection and preview remain required.
  - Include private collection Goal/Project/Task backlinks and legacy Reflection
    collections; a new collection type never lowers existing privacy.
- [ ] **P0** Run PH 8's image/audio, owner-isolation and portable backup/restore
  cases. Restore both supported legacy DB-only backups and new media bundles.
  Verify no missing asset is reported as a successful complete restore.
- [ ] **P0** Export a single structured entry and a multi-entry compendium with
  images and audio references. No internal template markers, machine metadata or
  absolute source paths appear in PDF; authored source remains unchanged.

- [ ] **P0** Check representative data values with explicit assertions.
  - Therapy collection and record IDs survive and all references point to
    approved targets. Archived data stays archived.
  - Export explicitly selected therapy fixtures before/after. Normalize
    generated timestamps in the test harness only and compare authored bytes.
  - The project tree still has one parent and two children. Effort remains
    weighted over leaf tasks and no parent contributes twice.
  - The independent task stays independent and its deadline/status
    values remain distinct.
  - The routine retains its local-date snapshot and previously recorded
    statuses. Notification expiry does not change its task linkage.
  - Verify an older notification failure remains a failure and a
    still-future notification stays scheduled after first open.
  - Verify existing UI locale, reminder window and backup settings values
    are intact after saving a new writing preference.
- [ ] **P1** Use a repeatable candidate evidence record.

  | Check | Record |
  | --- | --- |
  | Prior DB | Synthetic fixture name and applied prior schema version |
  | Forward migration | Expected migration filenames and observed order |
  | Data comparison | Assertion names and resulting pass/fail |
  | Backup restore | Validation result, version and restored invariants |
  | Privacy | No synthetic private markers outside explicit export |
  | Reopen | Second start applied zero additional migrations |

**Done when** fresh DB, supported upgrades, backup and restore preserve documented invariants.

## 7.4 — Bundle build and artifact evidence

**Objective.** Produce both package types from the same verified candidate.

- [ ] **P0** Build using `npm run tauri build` from the clean Windows checkout.
  - Confirm the packager emits the NSIS and MSI targets from `tauri.conf.json`.
  - Locate the bundles under `src-tauri/target/release/bundle/`.
  - Run SHA-256 on each candidate bundle.

  ```powershell
  Get-ChildItem -LiteralPath src-tauri/target/release/bundle/nsis -File |
    Get-FileHash -Algorithm SHA256
  Get-ChildItem -LiteralPath src-tauri/target/release/bundle/msi -File |
    Get-FileHash -Algorithm SHA256
  ```

  - Record actual file names, architecture, hashes, commit and build command.
  - Confirm installer names agree with expected application version.
  - Check bundled LICENSE, NOTICE and THIRD-PARTY-NOTICES resources
    and the existing embedded export resources.
- [ ] **P0** Install each artifact into its own clean snapshot. Avoid
  interpreting two concurrent installer types as a supported migration path.
  - Confirm each can open the main window and read the expected version state.
  - Close and re-open twice. Verify application readiness and Settings access.
- [ ] **P1** Use the distribution workflow later only on an approved tag.
  A local bundle smoke test does not produce public artifacts.

- [ ] **P1** Check the candidate artifacts independently of stale build outputs.
  - Record modification times before and after the build if reusing a target
    directory. Select the artifacts that match the candidate version.
  - For each bundle inspect its platform/architecture through the expected
    installer name and installation location. Record the actual machine.
  - Run the installer from a test directory with spaces and keep the default
    bundle's generated executable command line under observation in PH 1 cases.
  - Confirm a baseline uninstall in one test snapshot does not affect the
    other installer snapshot. Keep clean and upgraded runs distinguishable.
- [ ] **P1** Record exact manual outcomes in a small checklist.
  - Name the artifact and test account type.
  - Record whether Windows SmartScreen or WebView2 setup appeared.
  - Confirm application starts even after existing workspace settings restore.
  - Record the first failed case by ID and the feature subphase that owns it.

**Done when** both installer artifacts are identifiable and start on real Windows.

### Android release build

- [ ] **P0** Confirm the distribution channel, package identity and signing
  arrangements with the maintainer. Document the reproducible release build
  in setup and delivery steps in the release guide. Keep keys outside Git.
- [ ] **P0** Build the channel-appropriate signed artifact from the same
  revision as Windows. Verify versionName 0.2.0, increasing versionCode,
  signature, supported architectures and SHA-256. Record the source commit.
  The Windows workflow covers only Windows. Debug APKs are preview evidence.

## 7.5 — Packaged acceptance matrix

**Objective.** Verify each feature on installed WebView2 and the Windows shell.

- [ ] **P0** Run these tests on both installer variants and both clean and
  supported upgrade snapshots as applicable. Record pass/fail and evidence.

  | Case | Starting data or action | Expected result |
  | --- | --- | --- |
  | Startup install | Fresh sign-in and first app launch | Exactly one enabled Albada registration |
  | Startup Off | Toggle Off, then sign out and in | No app launch and Off survives manual opening |
  | Startup upgrade | Previous user preference Off | Upgrade leaves it Off |
  | Startup uninstall | Registration enabled | Only Albada's entry removed |
  | Spelling independent | ES interface and EN draft | English dictionary checks the prose |
  | Mixed writing | Selected EN, ES, DE and FR | Valid words in any selected dictionary accepted |
  | Missing dictionary | Remove selected proofing pack | Clear feedback, editing remains available |
  | Editor pointer | Select a word and right-click Bold | Correct Markdown and focus |
  | Editor keyboard | Shift+F10, navigate, escape | Menu usable; selection persists |
  | Clipboard and undo | Cut/paste and undo/redo | Expected source and caret restored |
  | Analytics | Open from Settings and try old URL | Canonical Settings report, no sidebar link |
  | Notification backlog | Open at noon with 09:00 and current records | Only timely toast; 09:00 in missed history |
  | Notification count | Review twenty missed rows | Badge updates; rows remain visible |
  | Notifications resume | Sleep past scheduled fixed slot | Missed without a late toast |
  | Collections | Approved model and prior therapy data | Approved behaviors and privacy pass |
  | Multimedia | Images/audio in Journal, Tasks, Projects and collection entries | Reopen, preview/playback and removal preserve owner isolation |
  | Portable media | Move source file; backup and restore into a different location | Managed resources still resolve; checksums pass |
  | Collection PDF | Structured entry and compendium with multimedia | Clean markers, visible images and usable audio references |
  | Emotion/mood suggestions | Select suggestions and custom text; change UI language | Suggestions localize; existing values and API shape remain unchanged |

  - Record Windows and WebView2 versions.
  - Use synthetic words for dictionary mutations.
  - Keep screenshot/test records free of private data and machine-specific paths.
- [ ] **P0** Re-run the affected gate after a packaging or application fix.
  Record the tested hash and candidate change together.
- [ ] **P1** Record regressions by phase/subphase and test scenario.
  Keep the release checklist open until the scope and test disposition are clear.

**Done when** manual acceptance evidence covers the package behavior that mocks cannot exercise.

### Android candidate acceptance

- [ ] **P0** Repeat the [Android matrix](../features/android-optimization/device-matrix.md)
  on the release build via the intended channel's test path. Include physical
  phone and tablet results, clean install and same-signature upgrade from a
  seeded test build. Keep untested hardware rows open. Verify Today, task
  completion and Journal persistence after force-stop in airplane mode.
- [ ] **P0** Recheck navigation, keyboard and local data after PH 6 and PH 8.
  Verify private entries stay isolated. Record supported features and Windows
  differences in release notes. Check both platforms again after shared fixes.

## 7.6 — Synchronize release metadata

**Objective.** Write notes and manifests for the exact approved release candidate.

- [ ] **P0** Update `package.json` version to `0.2.0`. Regenerate
  `package-lock.json` metadata with npm and verify both the root version
  and `packages[""].version`. Review dependency changes separately.
- [ ] **P0** Update `src-tauri/tauri.conf.json` and
  `src-tauri/Cargo.toml` package version to `0.2.0`. Refresh Cargo's app
  lock entry through Cargo and keep unrelated crate versions stable.
- [ ] **P0** Create `docs/release-notes/0.2.0.md` using the previous notes
  as a format reference.
  - Describe actual Windows startup, spelling behavior, editor menu,
    Settings Analytics, notifications and approved Collections.
  - Include supported upgrade/install details and known limitations
    backed by results. Keep unshipped ideas out of user-facing notes.
  - Review stale public-version wording in README and versioning policy
    with publication status in mind.
- [ ] **P0** Review version consistency and run the relevant gates and
  bundle checks again for the final versioned source. Capture new hashes.
- [ ] **P1** Record PR and merge decisions and final commit in the daily changelog.

- [ ] **P1** Check effective versions from the generated manifest data.

  ```powershell
  $package = Get-Content -Raw -LiteralPath package.json | ConvertFrom-Json
  $tauri = Get-Content -Raw -LiteralPath src-tauri/tauri.conf.json | ConvertFrom-Json
  $lock = Get-Content -Raw -LiteralPath package-lock.json | ConvertFrom-Json -AsHashtable
  if ($package.version -ne $tauri.version -or $lock.packages[""].version -ne $package.version) {
    throw "Albada application versions do not match"
  }
  ```

  - Use PowerShell 7 for the hashtable check.
  - Verify the Rust package and lock entry separately. Confirm the version
    in `0.2.0.md` and the name expected for each installer. Keep the SQLite
    migration head independent of these version values.

**Done when** all version sources agree and release notes reflect verified behavior.

## 7.7 — Publication approval and final record

**Objective.** Leave an exact release handoff for the maintainer.

- [ ] **P0** Compare the final main commit and intended tag target.
  Read `docs/releasing.md` and confirm `windows-alpha.yml` behavior for
  tag-driven draft generation and exact release notes.
  - Check the tag is new. Published tags and assets remain immutable.
  - Capture final CI run, notes path, candidate commit and artifact evidence.
  - Create or push the annotated `v0.2.0` tag only with explicit authorization
    for that operation. Publication likewise requires explicit direction.
- [ ] **P0** If authorized, inspect the resulting draft. Confirm matching
  commit, version, installer names and architecture before publication.
  - Validate the workflow built both expected assets.
  - If an artifact differs from the candidate, document the reason and
    verify the draft artifact using the same smoke cases.
- [ ] **P0** Verify the Android delivery candidate and Windows installers
  together before requesting publication approval. After authorized delivery,
  record both platform destinations and verify the available builds. Keep
  0.2.0 open while either platform is pending.
- [ ] **P1** Record the actual publication status and mark the verified
  tasks in the index. Treat an unpublished, verified candidate as ready
  for approval and a published candidate as complete only after checking
  the public release state when authorized.

**Done when** the release candidate and authorization status are accurately recorded.
