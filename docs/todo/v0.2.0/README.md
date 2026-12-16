# Albada 0.2.0 Roadmap

## Objective

Ship 0.2.0 on Windows and Android. Improve Windows startup, multilingual writing, editing, access to routine
analytics and notification delivery. Add independent Collections and local
multimedia across writing surfaces. Clinical review and the final Collections
data-model approval remain open. Release verification closes the work.

## Execution order

1. [x] [PH 0 — Contract and baseline](./ph_00-contract-and-baseline.md)
2. [ ] [PH 1 — Configurable Windows startup](./ph_01-windows-startup.md)
3. [ ] [PH 2 — Entry language and spellcheck](./ph_02-entry-language-and-spellcheck.md)
4. [ ] [PH 3 — Markdown editor context menu](./ph_03-editor-context-menu.md)
5. [ ] [PH 4 — Analytics in Settings](./ph_04-analytics-settings.md)
6. [ ] [PH 5 — Calm notification delivery](./ph_05-notification-delivery.md)
7. [ ] [PH 9 — Emotion and mood suggestions](./ph_09-emotion-and-mood-suggestions.md) · Shared frontend behavior; planning only
8. [ ] [Android PH 1–5 — Offline phone and tablet support](../features/android-optimization/README.md)
9. [ ] [PH 6 — Collections](./ph_06-collections.md) · Product direction recorded; model and clinical review pending
10. [ ] [PH 8 — Local multimedia](./ph_08-local-multimedia.md) · Required scope; planning only
11. [ ] [PH 7 — Verification and release](./ph_07-verification-and-release.md)

PH 2 supplies the language and spellcheck actions used by PH 3. The existing
Therapy area is sufficient for PH 1–5. Complete PH 9 and the Android pilot before PH 6. Android work can start
once the shared implementation base is integrated. Execute PH 6, then PH 8,
then PH 7. PH 9 supplies optional localized suggestions without changing emotion
or mood persistence. New phase IDs preserve existing phase references.
Check boxes reflect verified execution on the source branch recorded in the
[handoff](../../changelog/2026-12-16.md). Recheck Android after Collections and
multimedia land. PH 7 requires both platforms on the final candidate.

## Session handoff

Each feature phase has numbered subphases with implementation checklists,
code contracts and acceptance cases. Route tasks using the phase's role table.
Start with the first unchecked subphase and its latest relevant
[changelog entry](../../changelog/). Record the checkpoint by phase and subphase
ID at the end of each working day. Once a phase's checkboxes and completion
criteria are verified, mark its index row and update the
[development index](../main.md) with the next step and changelog link.

## Boundary

Quick thought capture, conversational behavior, AI transcription, runtime plugins
and a visual template builder remain outside active `0.2.0` work. Versioned entry
templates, existing Task/Project integration, collection Goal membership and local
images/audio are now included. See the [Collections design basis](./collections-design.md).
Journal and Collections remain independent.
