# PH 2 — Entry Language and Spellcheck

## Objective

Check the shared Markdown textarea using a writing language independent of the interface. Accept words from any selected installed dictionary in mixed mode and preserve authored Markdown until the user chooses an edit.

## Progress checkpoint — 2026-12-07

- [x] Implemented Windows dictionary discovery/checking and the Rust spelling
  commands, including source ranges, bounded requests and typed frontend APIs.
- [x] Added workspace writing-language preferences and connected the shared
  Markdown editor to language selection and spelling feedback.
- [x] Added automated coverage and passed the recorded frontend suite (832
  tests across 90 files), typecheck, lint, format check, build, Rust checks and
  Rust suite; see the [daily changelog](../../changelog/2026-12-07.md).
- [ ] Verify actual installed dictionaries and packaged WebView2 behavior in a
  disposable Windows profile, including mixed languages, IME, scrolling,
  missing dictionaries and preference persistence after restart.

This records implementation and automated verification only. PH2 remains open
until the installed acceptance above is completed. Continue at PH 1.7 first;
the project execution index still points there.

## Audit — 2026-12-16

Provider and editor tests cover mixed text, emoji offsets, debounce, queued revisions and IME suspension. The complete fixture matrix and installed dictionary checks remain open.

## Starting point

`src/components/markdown/MarkdownEditor.tsx` renders a controlled textarea using
`lang="en-US"` and browser spellcheck. `MarkdownField.tsx` wraps the textarea
and preview. `src-tauri/src/commands/markdown.rs` already opens a native
Windows dictionary for Add Word via `Win32_Globalization` and `Win32_System_Com`.

Use the native [Windows spell checker](https://learn.microsoft.com/en-us/windows/win32/api/spellcheck/nn-spellcheck-ispellchecker).
PH 3 consumes the same spelling state and actions from its menu.

## Agent routing

| Subphase | Role |
| --- | --- |
| 2.1 Provider probe and dictionary list | L2 |
| 2.2 Markdown source ranges and mixed checking | L2 |
| 2.3 IPC DTOs and private diagnostics | L2 |
| 2.4 Writing preference and workspace settings | L2 |
| 2.5 Shared editor language state | L1 |
| 2.6 Findings, suggestions and source preservation | L1 |
| 2.7 Installed verification and PH 3 handoff | L0 |

## 2.1 — Provider probe and dictionary list

**Objective.** Prove installed dictionary discovery and checking on Windows.

- [ ] **P0** In a disposable Windows profile install EN, ES, DE and FR proofing
  dictionaries. Record Windows and WebView2 versions and the exact returned tags.
  - Use `ISpellCheckerFactory::SupportedLanguages` to enumerate tags.
  - Call `IsSupported` and `CreateSpellChecker` with each exact tag.
  - Verify offline `Check` for a correct token and an intentional typo.
  - Compare `lang` attribute changes in the current packaged textarea.
    Record native browser results separately from the Rust provider results.
- [x] **P0** In `src-tauri/src/commands/markdown.rs` extract COM setup for reuse
  in a Windows-only `src-tauri/src/spellcheck/windows.rs`.
  - Start COM on a blocking worker thread. Balance every successful
    `CoInitializeEx` with `CoUninitialize` on that same thread.
  - Create, use and drop factory, checker and enumerators on that thread.
  - Free returned COM strings after copying them. Propagate errors without
    diagnostic payloads. Treat a null/error result separately from an
    empty set of suggestions or findings.
- [x] **P0** Return discovered tags sorted case-insensitively and deduplicated.
  Retain the provider's exact canonical tag spelling.
  - For an unsupported platform, return an explicit unavailable result.
  - Keep an empty available dictionary set distinct from a failed lookup.
  - Reuse the adapter for Add Word. Validate the existing word length and
    single-word requirement before invoking COM.
- [x] **P1** Fake the provider for automated tests. Cover duplicate tags,
  unavailable platform and installed dictionary removal after enumeration.

**Done when** a packaged build can discover and use actual dictionaries offline.

## 2.2 — Markdown source ranges and mixed checking

**Objective.** Return correct, stable UTF-16 ranges for misspelled prose.

- [x] **P0** Add `src-tauri/src/spellcheck/mod.rs` with a provider interface and
  a pure source scanning function. Register the module in `src-tauri/src/lib.rs`.
  - Use the existing `pulldown-cmark` dependency and `into_offset_iter()`.
  - Skip fenced/indented code, inline code, HTML, bare URLs, autolink
    destinations and link targets. Keep plain link labels and heading prose.
  - Tokenize original source slices. Keep letters, combining marks and
    interior apostrophes. Skip stand-alone punctuation, numbers and syntax.
  - For transformed parser text, use the original Markdown byte range.
    Skip ambiguous entity/escape boundaries instead of inventing offsets.
- [x] **P0** Build one byte-offset to UTF-16 lookup per checked revision.
  - Iterate `char_indices()` with a running `len_utf16()` sum.
  - Convert start and end separately and keep the end exclusive.
  - Never treat Rust UTF-8 byte offsets as textarea indices.
  - Example `"😀 hola errror"` gives `errror` at `[8, 14)` in the textarea.
- [x] **P0** Use one checker per selected tag within the blocking request.
  - Check the primary dictionary first and stop at the first accepting dictionary.
  - Cache by exact token text per request. Keep case distinctions.
  - A finding requires rejection by all enabled dictionaries. An error makes
    the current check unavailable and must not imply that a word is misspelled.
  - Group at most 16,384 prose UTF-16 units per provider batch and retain
    source-relative offsets. Parse the full Markdown revision before batching.
  - Check ordinary prose independently of headings/preview layout.
- [ ] **P0** Add fake-provider tests for known words in each language,
  one typo rejected by all, missing dictionaries, composed/decomposed
  accents, apostrophes and an emoji before a diagnostic.
  - Use `"Hello mundo Straße bonjour errror"` with four fake dictionaries.
  - Assert backtick code, a fenced block crossing a batch boundary, an
    inline URL and a link destination produce zero findings.

- [ ] **P0** Add a fake dictionary selector test suite to
  `src-tauri/src/spellcheck/mod.rs`. Use named fake providers rather than
  querying the host dictionary in Cargo tests.

  | Input | Languages | Expected finding |
  | --- | --- | --- |
  | `hola` | Spanish | None |
  | `hola` | English only | The whole token |
  | `hola world` | Spanish, English | None |
  | `errror` | Spanish, English | One finding |
  | `errror errror` | Spanish, English | Two ranges, one provider evaluation per tag |
  | `😀 errror` | English | UTF-16 start at 3 |
  | `errror` | English, failing second checker | Typed unavailable result |
  | `[errror](https://example.invalid/typpo)` | English | Label only |
  | `    const errror = 1;` on a code line | English | None |
  | Empty or no prose tokens | Any valid nonempty set | Empty results |

  - Assert the output is sorted by source offset and never overlapping.
  - Build tests with English-only words accepted/capitalized by the fake.
    Limit real dictionary assertions to known installed test profiles.

**Done when** multilingual findings point to the original textarea source without editing it.

## 2.3 — IPC DTOs and private diagnostics

**Objective.** Expose three bounded spelling calls alongside the existing Add Word command.

- [x] **P0** Add commands to `commands/markdown.rs` and register them in
  `tauri::generate_handler![…]` in `src-tauri/src/lib.rs`.

  | Command | Request | Successful response |
  | --- | --- | --- |
  | `list_spelling_languages` | none | `string[]` of canonical tags |
  | `check_markdown_spelling` | `{ text, languages }` | `{ start, end }[]` using UTF-16 |
  | `suggest_spellings` | `{ word, language }` | `string[]` limited to eight |
  | `add_word_to_native_dictionary` | `{ word, language }` | void |

  - Use camelCase arguments as expected by Tauri.
  - Require 1–4 unique supported language tags with the primary first.
  - Reject embedded NUL and requests above 262,144 UTF-16 units.
  - Search an empty document without invoking the provider, returning `[]`.
  - Validate word arguments with the existing single-word limit and use
    the primary dictionary for suggestions and explicit Add Word.
- [x] **P0** In `src/lib/tauri.ts` gate diagnostics for the three text-carrying
  commands. Keep the command label and safe error code. Suppress payload,
  raw error and error object logging for those calls.
  - Test all three commands with a distinctive synthetic substring.
    Assert that neither successful nor failed invocation logs contain it.
  - Keep the raw text out of backend logs, caches beyond the request,
    app telemetry and remote calls.
- [x] **P1** Grow `src/lib/api/markdownApi.ts` with validated wrappers.

  ```ts
  const spellingRange = z.object({
    start: z.number().int().nonnegative(),
    end: z.number().int().positive(),
  }).refine(({ start, end }) => end > start);
  const spellingRanges = z.array(spellingRange);
  ```

  - At the caller also reject an end past the input's UTF-16 length.
  - Add `markdownApi.test.ts` for command names, exact payloads, invalid DTO,
    unsupported service and invalid ranges.

**Done when** typed responses are enforced and text never reaches diagnostic logs.

## 2.4 — Writing preference and workspace settings

**Objective.** Persist a writing default while allowing independent draft overrides.

- [x] **P0** In `src-tauri/src/domain/settings.rs` add the optional
  `writing_spelling` setting to `WorkspaceSettings` with a serde default.
  Use the native JSON settings path with a targeted merge to preserve
  unrelated and unknown keys. Existing workspaces have no explicit preference.

  ```json
  {
    "writing_spelling": {
      "enabled": true,
      "primary": "es-ES",
      "additional": ["en-US", "de-DE"]
    }
  }
  ```

  - Missing entry defaults to enabled, then exact supported UI tag,
    first sorted tag of the same base language, then first supported tag.
  - Retain an explicitly chosen but missing tag across load and restart.
    Show it as unavailable and keep user text editable.
  - Disabling preserves the chosen tags for later re-enable.
  - Store no entry text or per-record preference in the database.
- [x] **P0** Add `get_writing_spelling_preference(workspace_id)` and
  `set_writing_spelling_preference(workspace_id, preference)` in
  `commands/workspace.rs` and wire `lib.rs` and `workspaceApi.ts`.
  - Get returns the explicit preference or `null` for automatic selection.
  - Store validates tag syntax, uniqueness and cardinality first.
    Explicit changes to language require available dictionaries.
    An Off toggle can keep previously selected missing tags.
  - Use `with_tx` for the settings read/merge/write. Preserve an
    existing unrelated settings update and return persisted fields.
- [x] **P0** Write model documentation before editing the persisted JSON
  shape. Add fixtures for existing empty/null JSON, a populated settings
  object, unknown keys, Off, duplicate tags and write failure.
  - Assert no migration and no modification to any authored entry row.
- [x] **P1** Mount `WritingSpellingPreference.tsx` on `src/app/settings/page.tsx`.
  Use the default workspace, save through the typed command, and refresh
  available languages on Retry. Locale switching cannot replace a saved tag.

**Done when** the workspace default survives restart and changing the UI locale.

## 2.5 — Shared editor language state

**Objective.** Give direct and wrapped editor consumers a consistent draft language control.

- [x] **P0** Put language/check state in `useMarkdownSpelling.ts` under
  `src/components/markdown/`. Instantiate it once per `MarkdownEditor`.
  - Expose `preference`, `setDraftPreference`, `languages`,
    `findings`, `getSuggestions`, `applySuggestion` and `addWord`.
  - Keep writing-language choices out of the formatting toolbar. Expose the
    draft primary, additional languages and Off through the PH 3 context-menu
    submenu; workspace defaults remain editable in Settings.
  - Scope override to the mounted draft. Remount/reopen uses the workspace
    default. Two editors open together can use different languages.
  - Avoid repeated initial IPC calls with the existing in-flight helper.
    Keep check state and findings per editor rather than sharing them.
- [x] **P0** Replace fixed `lang="en-US"` on the textarea with the selected
  primary tag when available. Disable browser spellcheck on the shared
  field to avoid contradictory native errors under Albada's selected mode.
  - Capture a monotonically increasing source revision per edit.
  - Debounce by 300 ms and keep at most one pending provider request per
    editor. Queue only the newest revision after completion.
  - Ignore results from an outdated text revision or language change.
  - Suspend checks during composition and resume on composition end.
  - Clear findings when disabled, unavailable or past the input limit.
- [x] **P1** Pass controls through `MarkdownField.tsx` and localize with
  `useMarkdownEditorChrome` and all four catalogs.
  - Use `Intl.DisplayNames` for tags and fall back to the raw tag on failure.
  - Confirm consumers in Journal, Therapy, Goals, Projects, Tasks and
    `ExportJobStatus.tsx` use the same logic without per-form proofreading.

**Done when** editor state follows the draft language without depending on UI locale.

## 2.6 — Findings, suggestions and source preservation

**Objective.** Show spelling feedback while leaving the textarea fully editable.

- [x] **P0** Add an aria-hidden mirror beside the textarea that renders exact
  source segments with range highlights. Match font, padding, wrapping, tab
  size, line-height and layout width. Synchronize scroll and resize.
  - Render as React text nodes. Keep source markup escaped.
  - Disable pointer events on the mirror and add a newline sentinel for
    trailing lines if required by the wrapping test.
  - Show findings in an accessible, collapsible floating panel inside the
    editor. Hide the panel entirely when there are no findings; list actions
    focus and select the real text range.
- [x] **P0** Reuse the existing selection commit path in `MarkdownEditor.tsx`.
  - Read the word from the matched range and verify source revision and
    exact text again before applying a suggestion.
  - Compute `value.slice(0, start) + replacement + value.slice(end)`.
  - Restore focus and set the caret to `start + replacement.length`.
  - Dictionary addition leaves the source untouched. Recheck after success.
  - Ignore a late result after edit, language change or editor unmount.
- [ ] **P1** Add Vitest cases for Unicode range selection, changed draft
  before suggest completes, unsupported service, slow result, Off,
  composition and two editors. Verify preview and explicit export receive
  unchanged source unless the user applied a suggestion.

- [ ] **P1** Add scheduler checks with fake timers in
  `MarkdownEditor.test.tsx`. Use one deferred result and an explicit
  language change rather than relying on wall-clock sleeps.
  1. Type `er` and advance 299 ms. Verify zero spelling invokes.
  2. Add `rrror` and advance 300 ms. Capture the first promise.
  3. Change the language while that request is pending.
  4. Resolve the outdated promise and assert no old highlight appears.
  5. Resolve the queued request and assert only its ranges render.
  6. Apply a suggestion after moving the selection to another word.
     Verify the intended captured range only, or a no-op if stale.
  7. Unmount before a response and assert no update to a second editor.
- [ ] **P1** Verify mirror layout on a known monospace test draft.
  - Use long wrapped lines, an emoji before a typo, a blank final line,
    resize and scroll in both split and editor-only modes.
  - Verify the right underline range in the Windows UI, and use the
    accessible list for deterministic browser-based tests.

**Done when** users can find and correct misspellings through the actual textarea.

## 2.7 — Installed verification and PH 3 handoff

**Objective.** Prove language selection and mixed mode on packaged Windows.

- [x] **P0** Run the focused checks.

  ```powershell
  npm run typecheck
  npm run test -- MarkdownEditor MarkdownField markdownApi parity
  cargo test --manifest-path src-tauri/Cargo.toml spellcheck
  npm run rust:fmt:check
  npm run rust:clippy
  ```

- [ ] **P0** Verify ES interface with EN drafting, EN interface with ES
  drafting, and mixed EN/ES/DE/FR. Use current installed proofing dictionaries
  and fixtures that contain real typos plus correct words in those languages.
- [ ] **P0** Repeat with a missing dictionary, no network, IME composition,
  a large draft while scrolling and explicit Add Word in a disposable profile.
  Switch to preview and confirm no checking of read-only preview output.
- [ ] **P1** Record the exact runtime/dictionaries, result and next unchecked
  item. Pass PH 3 the shared language and suggestion action names.

- [ ] **P1** Verify dictionary changes after an application restart.
  Uninstall a proofing pack in the test profile and re-open a draft that
  uses it as the saved default. Confirm its tag stays visible, feedback
  explains unavailability, and switching to an installed tag resumes checks.

**Done when** the tested selector and actions are ready for reuse by the menu.
