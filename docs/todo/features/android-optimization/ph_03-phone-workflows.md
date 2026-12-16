# PH 3 — Phone workflows and editor

## Objective

Make the existing Today → task → journal flow comfortable to complete on compact Android screens, including when the device is offline.

## Starting point

- Today loads `src/app/today/page.tsx`, `src/components/today/PlanningRitualModal.tsx`, `TodayTaskList.tsx` and `TodayBlockList.tsx`. It calls the typed daily-plan, task and block APIs under `src/lib/api/`.
- A standalone task uses `src/app/tasks/new/page.tsx`, `src/components/tasks/TaskForm.tsx` and `createTask` in `src/lib/api/taskApi.ts`. Today and `src/app/tasks/[id]/page.tsx` call `completeTask` through the same typed boundary. Commands `create_task` and `complete_task_cmd` are in `src-tauri/src/commands/task.rs`.
- The journal uses `src/app/journal/new/page.tsx`, `src/components/journal/JournalForm.tsx`, `src/lib/api/journalApi.ts` and `create_journal_entry` in `src-tauri/src/commands/journal.rs`. Its Markdown primitives live in `src/components/markdown/MarkdownField.tsx`, `MarkdownEditor.tsx` and `MarkdownPreview.tsx`.

## 3.1 — Today and standalone tasks

- [ ] **P0** At 320–599 px, order the existing Today sections in a single column with day title, planning action, selected tasks and blocks reachable before secondary data. Keep task completion and scheduling as explicit user actions. In `TodayTaskList.tsx`, let titles wrap, group related controls and use text/accessibility names for icon-only controls. Keep long labels and deadline badges from forcing horizontal overflow.
- [ ] **P0** Make `PlanningRitualModal.tsx` fit the visible height, with scrollable step content and an accessible, reachable Continue/Finish control. Preserve step order, validation, selected tasks and the indicated focus across typing, rotation and keyboard dismissal.
- [ ] **P0** Adapt `TaskForm.tsx` and `src/app/tasks/[id]/page.tsx` at compact widths. Use single-column field groups, allow the status actions to wrap, and ensure the title field and primary save button remain reachable during validation. Preserve standalone task identity and current status transitions. Cover title validation, long titles, double-tap save, touch-only completion and rapid return to Today. If an existing form allows double-submit, apply a pending guard around its existing IPC call and retain values after a recoverable error.
- [ ] **P1** Extend Today/page and PlanningRitualModal tests only where adaptive interactions need coverage. Use `src-tauri/tests/task_lifecycle.rs` for the task boundary. Add viewport-based Playwright smoke that creates a standalone task, selects it in Today's ritual and completes it. Keep synthetic plan/block fixtures aligned with the current DTOs, including lifecycle fields.

**Done when** a user can create, select and complete one task from Today using only touch on the Motorola-size profile. After a single successful save, one task exists; a failed save leaves the draft available for retry.

## 3.2 — Journal typing and save

- [ ] **P0** In `JournalForm.tsx` and the shared Markdown components, keep the title and body easy to reach in a single compact column. Let the existing formatting controls wrap or scroll in their own row, and keep editor/preview switches named. Use the existing Markdown source and locale strings. Avoid changing Windows spellcheck and context menu behavior to solve touch-specific selection.
- [ ] **P0** Test composition and accented Spanish text on the Android WebView with native IME. Keep the visible caret in scroll range as the keyboard opens. Press Back to dismiss the IME, rotate and return to the field, then save exactly once. Ensure Android text handles, long press, paste and selection still work. If app-owned context-menu or spelling handlers interfere, retain the browser/IME behavior on touch while preserving the existing desktop feature.
- [ ] **P0** Use the existing journal create wrapper and error display. Verify a body containing `áéíóú ñ`, emoji, a bulleted list and line breaks survives a native offline save and process restart byte-for-byte as Markdown. A failed create retains typed text. Mid-edit process death is a separately recorded policy outcome and does not silently create an entry.
- [ ] **P1** Cover content equality, submit state and tap targets with existing JournalForm/Markdown tests and focused browser cases. Run the native acceptance case on at least the Android reference profile and one physical OEM when available.

**Done when** typing, saving and reopening remain usable with the keyboard open and the saved source matches the entered content after relaunch offline.
