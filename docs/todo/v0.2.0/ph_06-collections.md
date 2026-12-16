# PH 6 — Collections

**Status.** Owner product direction recorded on 2026-12-15. Final relationship
cardinalities, migration design and structured CBT catalog remain pending.

## Objective

Turn the existing Therapy area into Collections as a feature of
`0.2.0`, with a model informed by the owner's therapeutic and pedagogical
research. Preserve the privacy and data integrity of existing therapy records.
Journal remains entirely independent. Follow the
[design basis](./collections-design.md) for confirmed scope, candidate reference
tables, marker-safe Markdown and legacy reflection continuity. PH 8 adds shared
local multimedia after this phase; PH 7 verifies the integrated candidate.

## 6.1 — Receive the owner-approved model

**Objective.** Obtain the domain decisions that will govern migration and UI.

- [ ] Receive the owner's approved collection and entry model after research,
  including their lifecycle, privacy boundary, and any explicit relationship
  to Tasks and export selection.
- [x] Record the owner's product direction: General, CBT Therapy, Learning and
  Creativity; stable template section IDs; clean individual/compendium PDFs;
  existing Task/Project integration; collections may belong to Goals; legacy
  reflection without forced reformulation. This is not final schema approval.
- [ ] Resolve psychologist feedback on exercise selection, wording, optional
  scales and unsupported self-guided uses. No consultation has occurred yet.
- [ ] Resolve proposed one-primary-goal/one-primary-collection cardinalities and
  private-reference presentation without changing existing task ownership.
- [ ] Confirm the owner-approved scope for `0.2.0` before expanding this
  placeholder. Pending approval, keep the existing Therapy area, records,
  links and export workflow available for PH 1–5.

**Done when** the owner supplies the model and approves the implementation
boundary. Implementation checklists, DTOs and migrations follow that approval.

## 6.2 — Prepare the implementation plan after approval

**Objective.** Turn the approved model into a migration-safe execution plan.

- [ ] Map it against the current therapy tables in `001_initial_schema.sql`,
  repositories and commands under `src-tauri/src/`, routes in `src/App.tsx`,
  import provenance, backup validation and explicit export selection.
- [ ] Use the concrete relationship and round-trip acceptance cases in the
  design basis. Plan new numbered migrations only after model approval; coordinate
  resource ownership/backup/export changes with PH 8.
- [ ] Replace this placeholder with numbered implementation subphases and a
  synthetic upgrade matrix. Require original IDs, authored Markdown and
  language, archive state and references to survive wherever the approved
  model preserves these entities. Test isolation from general views,
  notifications and generic exports, and retain explicit therapy export
  selection and preview.

**Done when** the approved plan has concrete migration, privacy and
verification steps. Complete those steps before closing PH 6.
