# PH 3 — Markdown Editor Context Menu

## Objective

Expose existing formatting and PH 2 writing tools from a scoped right-click menu on the shared Markdown textarea, with keyboard navigation and plain-text clipboard actions.

## Progress checkpoint — 2026-12-07

- [x] Implemented the shared Markdown editor context menu for formatting,
  spelling actions, language choices and explicit plain-text clipboard
  actions. Selection snapshots guard delayed actions against changed drafts.
- [x] Added component and editor regression coverage; the recorded full
  frontend suite (832 tests across 90 files), typecheck, lint, format check,
  build and Rust checks passed. See the
  [daily changelog](../../changelog/2026-12-07.md).
- [ ] Verify native focus, clipboard, undo/redo, IME and layout behavior in
  the packaged Windows WebView2 app across the listed editor surfaces.

This is an implementation checkpoint, not phase acceptance. PH3 remains open
until packaged WebView2 verification is recorded. Continue at PH 1.7 first;
the project execution index still points there.

## Audit — 2026-12-16

Toolbar and menu actions share formatting helpers. The proposed unified dispatcher, full form integration matrix and installed undo behavior remain open.

## Starting point

Keep `MarkdownEditor.tsx` as the only formatting surface. It already has
`commitNext`, `applyInlineFormat`, `applyListFormat`, `insertHeading`
and shortcuts for bold, italic and link. `MarkdownField.tsx` owns the
preview and passes translated editor chrome. Start after PH 2 verifies
the writing language and spelling actions.

## Agent routing

| Subphase | Role |
| --- | --- |
| 3.1 Selection snapshot and shared commands | L1 |
| 3.2 Open and dismiss the editor menu | L1 |
| 3.3 Formatting and spelling menu items | L1 |
| 3.4 Plain-text clipboard and transactional edits | L2 |
| 3.5 Regression tests across editing surfaces | L1 |
| 3.6 WebView2 acceptance and handoff | L0 |

## 3.1 — Selection snapshot and shared commands

**Objective.** Make menu, toolbar and shortcuts call the same formatter.

- [x] **P0** Add the action type and the captured selection shape close to
  `MarkdownEditor.tsx`. Use the real textarea ref. Keep offsets UTF-16.

  ```ts
  type MarkdownFormat =
    | "bold"
    | "italic"
    | "link"
    | "list"
    | { heading: 2 | 3 | 4 | 5 | 6 };

  type SelectionSnapshot = {
    value: string;
    start: number;
    end: number;
    direction: HTMLTextAreaElement["selectionDirection"];
    revision: number;
  };
  ```

- [ ] **P0** Add `runFormat(action, snapshot?)`.
  - For an open menu require the same textarea, source revision and value.
  - Restore the captured range with `setSelectionRange` before calling
    the existing helper. Toolbars and shortcuts can use the live range.
  - Dispatch Bold to `applyInlineFormat` with `**`, Italic with `*` and
    Link with `[` and `](link_here)`. Retain the existing placeholder text.
  - Dispatch List and Heading to existing helpers.
  - Route toolbar, existing key handlers and new menu callbacks here.
  - Keep Tab, pairing, Backspace and list continuation behavior intact.
- [ ] **P0** Extend `MarkdownEditor.test.tsx` with same-output assertions.
  - Select `alpha` and compare toolbar, Ctrl+B and menu output `**alpha**`.
  - Repeat for Italic, Link, multiselect List and replacing an existing H2.
  - Start with collapsed caret and compare placeholder insertion and focus.
  - Start with backward selection after emoji and assert exact range.

- [x] **P0** Capture snapshots with a helper local to the editor. Advance the
  revision on writes, prop replacements and draft reset.

  ```ts
  function capture(
    textarea: HTMLTextAreaElement,
    revision: number,
  ): SelectionSnapshot {
    return {
      value: textarea.value,
      start: textarea.selectionStart,
      end: textarea.selectionEnd,
      direction: textarea.selectionDirection,
      revision,
    };
  }
  ```

  - Keep the DOM element identity alongside the snapshot while the menu
    is open. A detached textarea cannot receive an asynchronous edit.
  - Read selected text from the captured value. Use the current textarea
    value only to verify that the snapshot is still valid.
  - Avoid duplicating snapshot source in React history or diagnostic logs.

**Done when** all three entry points produce the same Markdown and selection.

## 3.2 — Open and dismiss the editor menu

**Objective.** Bind the popover to the intended textarea without leaking global state.

- [x] **P0** Create `MarkdownContextMenu.tsx` next to `MarkdownEditor.tsx`.
  - Render through a portal into the application document.
  - Only the editable textarea handles `contextmenu`.
  - For a pointer inside an active selection, capture the selection before
    focus enters the menu. Prefer the range currently exposed by the DOM
    after the platform updates the caret. Verify right-click preserves a
    selected word in real WebView2.
  - Bypass the custom menu while composing or when field is read-only.
    Leave document links, other inputs and previews with normal menus.
  - For native Menu key or `Shift+F10` call the same open function once
    and anchor to the textarea bounding rect. Ignore a synthetic duplicate
    contextmenu event from keyboard dispatch.
- [x] **P0** Position the portal using the client coordinates.
  - Measure after render using `useLayoutEffect`.
  - Clamp top and left to viewport minus measured dimensions with an
    8 px gap. Use an internal scrollbar if the menu exceeds the viewport.
  - Close on outside pointerdown, viewport/editor scroll, resize or unmount.
  - Close on invalidation of the captured source revision. Do not apply
    asynchronous edits to a replacement field.
- [x] **P1** Render labeled `role="menu"` and menuitem buttons using
  roving `tabIndex`. Handle ArrowUp/Down, Home/End and Enter/Space.
  - ArrowRight opens the active submenu. ArrowLeft returns to the item
    that opened it. Escape closes the submenu before closing the root.
  - Tab closes and allows ordinary navigation. On Escape or action
    restore textarea focus. Outside click keeps focus on the clicked target.
  - Disabled rows cannot run from keyboard or mouse.
- [ ] **P1** Test opening from pointer and both keyboard triggers, viewport
  edges, multiple editor instances, scrolling, unmount and Escape.

- [ ] **P1** For keyboard navigation, verify focus order with actual menu
  item elements in this sequence.

  | User action | Focus and observable state |
  | --- | --- |
  | Shift+F10 from textarea | Open once, first enabled menuitem focused |
  | ArrowDown at last enabled item | First enabled item focused |
  | ArrowUp at first enabled item | Last enabled item focused |
  | Home / End | First / last enabled item focused |
  | ArrowRight on Heading | H2 focused in submenu |
  | ArrowLeft in submenu | Return focus to Heading |
  | Escape in submenu | Parent menu stays open |
  | Escape in parent | Menu unmounted, textarea restores focus |
  | Click outside | Menu unmounted, outside element keeps focus |
  | Scroll/resize | Menu unmounted, no programmatic source change |

  - Locate focus by accessible role and name instead of private class names.
  - Test that opening on one textarea cannot close a second field's
    normal keyboard operations when the first menu is gone.

**Done when** a keyboard user can open, navigate and close the menu for the active field.

## 3.3 — Formatting and spelling menu items

**Objective.** Wire exact actions to menu rows and keep translations centralized.

- [x] **P0** Render items in this order with separators between groups.

  | Group | Items | Enabled condition |
  | --- | --- | --- |
  | Clipboard | Cut, Copy, Paste, Select All | Cut/Copy require nonempty selection |
  | Formatting | Bold, Italic, Link, List, Heading | Editable textarea |
  | Corrections | Up to eight suggestions, Add to Windows dictionary | Valid spelling range or selected word |
  | Language | Writing language controls | Provider available or Off selectable |

  - Heading submenu repeats the current `HEADING_LEVELS` 2–6.
  - Display shortcut hints for Bold, Italic and Link without registering
    additional hotkeys.
  - Select All focuses the editor and calls `textarea.select()`.
  - Keep draft language access in this submenu and workspace defaults in
    Settings; do not add language controls to the formatting toolbar.
- [x] **P0** Use the PH 2 findings to choose a word under the caret or
  overlapping a single-word selection. Request suggestions only when
  a matching finding exists. Check snapshot revision before rendering
  the result and again before applying.
  - Use primary dictionary for suggestions and Add Word.
  - Keep Add Word unavailable for mixed selections, whitespace-only spans,
    punctuation-only spans or missing primary.
  - Mark active language with `menuitemradio`/`aria-checked` and additional
    dictionary choices with `menuitemcheckbox` semantics.
  - Changing language updates the draft override. It leaves Markdown untouched.
- [x] **P1** Add `common.markdownEditor.contextMenu` keys through
  `src/lib/i18n/resources.ts`, catalogs and `useMarkdownEditorChrome`.
  - Translate clipboard labels, menu names, disabled/error feedback,
    and language groups in EN, ES, DE and FR.
  - Keep the current accessible toolbar labels and default fallback for
    standalone direct `MarkdownEditor` callers.

**Done when** formatting and spelling actions work from a single localized menu.

## 3.4 — Plain-text clipboard and transactional edits

**Objective.** Implement clipboard actions with permission failures and late results handled.

- [x] **P0** Add the [Tauri clipboard manager](https://v2.tauri.app/plugin/clipboard/).
  - Add `tauri-plugin-clipboard-manager` in `src-tauri/Cargo.toml` and
    `@tauri-apps/plugin-clipboard-manager` in `package.json`.
  - Regenerate the two lockfiles with their package managers.
  - Register `tauri_plugin_clipboard_manager::init()` on the desktop builder.
  - Add only `clipboard-manager:allow-read-text` and
    `clipboard-manager:allow-write-text` to the main-window capability.
  - Keep clipboard values out of logs and never read clipboard at menu open.
- [x] **P0** Wrap `readText` and `writeText` behind a small
  `src/lib/editorClipboard.ts` adapter for fake-backed tests.
  - On browser development use the corresponding `navigator.clipboard`
    methods only when available and user requested an action.
  - Copy the captured range. Empty selection invokes no write.
  - Cut writes the captured range first. Remove text only when the write
    succeeds and the editor source revision and target still match.
  - Paste reads plain text and replaces the captured range only if it
    still refers to the same revision and editor. Cancel cleanly on
    stale result. Restore selection on failure for the same live target.
- [ ] **P0** Reuse one explicit edit transaction for Draft edits.

  ```ts
  const next = value.slice(0, start) + insertion + value.slice(end);
  const caret = start + insertion.length;
  commitNext(textarea, next, caret, caret, onChange);
  ```

  - Check both browser typing and menu edits with Ctrl+Z / Ctrl+Y in
    installed WebView2. Prefer an integration that preserves the native
    undo stack. If the controlled commit clears it, implement bounded
    shared history for those programmatic mutations and test normal typing
    around them. Keep ordinary keyboard clipboard actions native.
- [ ] **P1** Mock both read/write failures and late async results. Assert
  an edit after Cut starts cannot cause deletion of its new range.

- [ ] **P0** Assert exact expected edits using a synthetic input value.

  | Document | Selection | Action | Expected value |
  | --- | --- | --- | --- |
  | `alpha beta` | `[0, 5)` | Copy | `alpha beta` with clipboard `alpha` |
  | `alpha beta` | `[0, 5)` | Cut | ` beta` with caret 0 |
  | `alpha beta` | `[6, 10)` | Paste `é😀` | `alpha é😀` with caret 9 |
  | `alpha beta` | `[6, 10)` | Paste denied | Original value and range |
  | `alpha beta` | `[0, 5)` | Cut then external value change | Newer value untouched |
  | `alpha beta` | Caret 5 | Paste `<b>x</b>` | Literal source with no HTML execution |
  | `alpha beta` | Caret 5 | Cut | No clipboard command |

  - Mock a deferred clipboard write and then force an editor rerender.
    Assert no call to `onChange` after the outdated operation resolves.
  - Resolve a paste while another editor is focused and confirm the
    captured editor is the only possible target. Cancel if no longer valid.
  - Verify no duplicated clipboard call after pressing Enter on a menu row.

**Done when** clipboard works on packaged Windows without erasing text on denial.

## 3.5 — Regression tests across editing surfaces

**Objective.** Prove the same menu works through the real Markdown consumers.

- [ ] **P0** Add integration fixtures for Journal new/edit, existing
  Therapy record and Task description using the shared editor component.
  - Open menu when the form has two editable Markdown fields.
  - Format in one field and assert the other field and preview are unchanged.
  - Paste multiline Markdown and confirm submit receives plain Markdown.
  - Select a writing language from the menu, type a typo, apply a suggestion,
    and confirm the exact source snapshot follows through save.
  - Verify preview-only mode has no app editor context menu.
- [x] **P1** Run locale parity for all menu keys.
  - Verify German overflow, French accents and Spanish status labels.
  - Confirm the applied formatting markers are language-neutral.
  - Run keyboard and pointer tests for the same action names.
- [ ] **P1** Verify no imported raw HTML becomes executable through paste
  or through the existing Markdown preview. Preserve preview escaping.

- [ ] **P1** Verify snapshots across parent rerenders.
  - Render the editor with an existing draft and open the menu.
  - Change a non-editor prop such as a form label. Confirm that a still-valid
    snapshot remains usable and is not accidentally applied twice.
  - Change the controlled Markdown value from a fixture reset. Confirm
    the previous snapshot invalidates, including outstanding clipboard reads.
  - Press Ctrl+B with the menu closed and confirm it makes one formatting
    transaction. During IME composition verify that shortcut handlers
    leave the composition interaction intact.
- [ ] **P1** Test view and form lifecycle.
  - Use Split, Editor only and Preview only with the same draft.
  - Opening the menu never calls the form submit callback.
  - Toolbar controls retain `type="button"` after sharing the action path.
  - Switch to Preview only while a menu is open. The menu disappears,
    preview renders the same Markdown and no pending action refocuses a
    hidden or detached textarea.
  - Restore Editor only and verify caret and normal text entry.

**Done when** shared forms and preview behavior pass without per-form menu copies.

## 3.6 — WebView2 acceptance and handoff

**Objective.** Exercise native focus, clipboard and undo behavior on Windows.

- [x] **P0** Run `npm run typecheck`, `npm run lint`,
  `npm run test -- MarkdownEditor MarkdownField parity` and
  `npm run rust:clippy`. Build before relying on WebView2 behavior.
- [ ] **P0** In the installed app exercise this flow.
  1. Right-click a selected word and click Bold.
  2. Undo and redo with the existing Windows shortcuts.
  3. Open with Shift+F10 and navigate to Heading.
  4. Escape back to the editor and confirm selected text persists.
  5. Copy and cut, then paste from another Windows app.
  6. Switch language, then correct a typo and add a synthetic word.
  7. Check that right-click on a preview is still native.
  8. Open near the bottom-right viewport edge and reach every action.
- [ ] **P1** Verify regressions with IME composition and scroll-sync while
  the split preview is open. Record Windows/WebView2 build and result.

**Done when** the context menu passes in a packaged app and the next step is PH 4.1.
