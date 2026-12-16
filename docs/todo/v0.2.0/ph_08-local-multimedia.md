# PH 8 - Local multimedia

Status: required 0.2.0 scope, planning only. Execute after PH 6 and before PH 7.
The ID preserves existing PH 7 references; numbering is not execution order.

## Objective

Attach and embed local images and audio in Journal entries, Task Markdown,
Project Markdown and collection entries. Preserve independent domain ownership,
therapy privacy, portable backups and explicit export selection. Audio PDF output
is a reference, not transcription. No AI, network storage or recording is required.

## 8.1 - Approve the attachment lifecycle contract

- [ ] Specify import, preview/playback, embed, unlink, archive and deletion behavior
  for supported image/audio formats; document byte/dimension limits and supported
  codecs tested in installed WebView2. Unsupported media must remain recoverable
  as an attachment with clear feedback, never a misleading broken embed.
- [ ] Update `docs/architecture.md` with the approved media model before adding a
  numbered migration. Read `commands/backup.rs`, `export/selection.rs`,
  `export/runner.rs`, `export/compiler.rs`, Markdown API and all affected forms.
- [ ] Use Rust-owned managed copies under app data, not persistent references to
  the source file in Downloads. Store opaque resource IDs in Markdown and resolve
  them through the native boundary; never expose machine filesystem paths in TSX.
- [ ] Propose `attachments` with ID, workspace, managed relative storage key,
  display filename, detected media type, byte size, checksum, lifecycle and dates.
  Separate bytes/metadata from ownership and from individual embed occurrences.
- [ ] Prefer per-domain FK link tables (`journal_entry_attachments`,
  `task_attachments`, `project_attachments`, `collection_entry_attachments`) over
  unenforced polymorphic owner IDs. Include a stable field/section key where the
  entity has multiple Markdown fields. One attached resource may be referenced
  repeatedly in its owner; removal of one occurrence does not delete the file.
- [ ] In 0.2.0 disallow cross-owner sharing of attachment IDs; an explicit copy
  gets a new owner-scoped resource. Do not globally deduplicate private content.
  Derive access from the owner, including archived/private owners.

Done when data shape, limits, privacy, Markdown token syntax and lifecycle are
documented; no applied schema or supported codec is claimed without evidence.

## 8.2 - Native import, resolution and forward migration

- [ ] Add the next available contiguous migration under `src-tauri/migrations/`;
  never edit public baseline 001 or an already released migration. Add native
  models/repos/DTOs and thin commands using the current workspace patterns.
- [ ] Validate actual file signatures, sizes, allowed formats and ownership;
  original display names never control storage paths. Reject traversal, absolute
  resource keys and symlink/reparse-point escapes during import and resolution.
  Never load remote media automatically or render arbitrary active SVG/HTML.
- [ ] Stage bytes, checksum and atomically promote to managed storage. SQLite
  cannot transact filesystem writes: define a pending/ready state with compensating
  cleanup and crash recovery. A committed ready link must resolve to valid bytes.
- [ ] Keep transient failures visible, preserve the original user-selected file,
  and test duplicate imports, cancellation, disk full, failed DB commits and
  restart after interruption with disposable data.
- [ ] Return safe preview/playback capabilities only after native owner checks;
  revoke them on unlink/deletion as applicable. Never trust a Markdown token alone
  as permission to load another entry's attachment.

Done when new and upgraded synthetic databases support checked resource access
and filesystem/DB failures do not produce falsely successful attachments.

## 8.3 - Shared editor integration without domain merging

- [ ] Extend `src/lib/api/markdownApi.ts` or a dedicated typed attachment API,
  schemas/types, `MarkdownEditor.tsx`, `MarkdownField.tsx` and `MarkdownPreview.tsx`.
  Add native commands under `src-tauri/src/commands/` and register in `lib.rs`.
- [ ] Offer explicit file selection, image preview with alternative text, audio
  controls without autoplay, upload/import state and a useful missing-file state.
  Keep raw HTML disabled and route media through the checked resource resolver.
- [ ] Integrate Journal, Task and Project forms plus PH 6 collection section forms.
  Save resource references with the owning document; account for unsaved drafts
  and discard/cancel so staging does not leak files or delete saved resources.
- [ ] Preserve selection, undo/redo, source editing, entry-language spellcheck,
  keyboard accessibility and all four interface locale catalogs. No transcription
  command or external service appears in 0.2.0.

Done when each domain can insert, save, reopen, remove and recover from missing
media, including multiple fields/sections and repeated references to one resource.

## 8.4 - Backup, restore and garbage collection

- [ ] Extend the backup format to include bytes and checksums, not only SQLite.
  The current `commands/backup.rs` backs up `.db.backup` with a v1 manifest;
  define a new versioned bundle while retaining supported DB-only restores.
- [ ] Capture DB references and resource bytes coherently; validate manifest,
  checksum, ownership, sizes and paths before activation. Reject archive traversal
  and decompression limits violations. Restore DB and resources with staging,
  recovery and rollback; never activate a DB pointing at an incomplete bundle.
- [ ] A legacy DB-only backup restores without media; missing resources in a
  new-format backup are validation failures, not silently ignored omissions.
- [ ] Unlink does not immediately erase bytes needed by another occurrence or an
  in-flight export/backup. Use explicit retention and recoverable orphan cleanup;
  archive is not deletion. Verify clean reopen and cancelled/failed restore.

Done when a backup restored into a different synthetic app-data location has
working media and preserves therapy isolation and original authored source.

## 8.5 - Export and compendium behavior

- [ ] Resolve only the attachments of explicitly selected owners in
  `export/selection.rs`; do not follow Task/Project links into private collections.
- [ ] Wire managed relative assets into `export/runner.rs`: the compiler already
  accepts supplied attachments but the current runner passes `Vec::new()`.
  Adapt internal resource IDs to validated export-relative keys in an export copy.
- [ ] Define an image format allowlist tested against the embedded compiler.
  Generate PDF image content with captions/alternative text; warn on unavailable
  or unsupported media. No network fetch or arbitrary filesystem lookup.
- [ ] Audio becomes a numbered reference with display name, optional user-written
  transcript and a relative file reference in portable Markdown/asset bundles.
  A PDF alone does not contain playable audio: offer a PDF + attachments package
  when needed. Never print internal tokens or original absolute source paths.
- [ ] Apply PH 6 marker cleanup for both single-entry and compendium PDFs.
  Preserve original source and unknown content; never strip authored images via
  inherited template cleanup defaults. Preview exclusions and warnings.

Done when preview matches final PDF/compendium and portable bundles resolve media
after moving folders, with no internal markers, path leakage or private assets.

## 8.6 - Verification and handoff

- [ ] Add native integration tests for FK ownership, workspace/privacy isolation,
  missing bytes, traversal, staged crash recovery, unlink/GC and backup/restore.
- [ ] Add component/API tests for safe resolution, drafts, undo/redo and accessible
  error/playback controls. Add export cases for repeated assets, two owners with
  the same filename, audio references and selected private compendia.
- [ ] Run applicable setup gates: typecheck, lint, format, frontend tests/build,
  Rust fmt/clippy/test and E2E. Record unavailable commands without closing checks.
- [ ] Verify installed NSIS/MSI on clean and upgraded disposable workspaces:
  file selection, supported codecs, moved-source independence, privacy, backup,
  restore and PDFs. PH 7 consumes the evidence; no public release is authorized.

Done when every supported domain and media/export/restore path has evidence;
implementation and packaged acceptance boxes remain open until actually verified.
