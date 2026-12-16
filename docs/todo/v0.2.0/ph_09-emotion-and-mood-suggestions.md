# PH 9 - Emotion and mood suggestions

Status: owner direction recorded on 2026-12-15; planning only. Implement the
shared controls in Journal before PH 6 consumes them in Collections. Preserve
existing phase IDs and the outstanding PH 1.7 execution checkpoint.

## Objective

Offer localized, optional suggestions wherever Albada already asks for emotions
or mood, alongside unrestricted user wording. Keep Journal and Collections
independent and preserve their persistence contracts. Do not add emotion fields
to Tasks, Projects or other domains merely to reuse this component.

## 9.1 - Define the interaction and suggestion catalog

- [x] Record owner direction: suggestions first, custom wording always available,
  all four supported UI languages, no persistence redesign for this change.
- [ ] Provide an emotions control with multiple selectable suggestions, removable
  selected values and an explicit custom-text input. Keep suggestion order stable;
  selecting a value appends it, removing it does not modify other values.
- [ ] Provide a separate mood control with one suggested or custom text value.
  Ask about emotions during the relevant event or moment, and about the overall
  mood during the period covered by the entry. Make the period clear in the
  prompt. Use “today” for a daily entry and “right now” for a current check-in.
- [ ] Leave both empty until the user chooses or writes something. Never infer
  mood from emotions or require a positive result. Keep Energy separate and do
  not add an intensity scale, score or emotion hierarchy in this phase.
- [ ] Start with Plutchik's eight categories plus four everyday descriptors
  (worry, frustration, calm and relief). Review all labels with native speakers
  and discuss the thought-record wording with the psychologist reviewers.

| Internal UI key | Spanish | English | German | French |
| --- | --- | --- | --- | --- |
| joy | Alegría | Joy | Freude | Joie |
| sadness | Tristeza | Sadness | Traurigkeit | Tristesse |
| fear | Miedo | Fear | Angst | Peur |
| anger | Enojo | Anger | Wut | Colère |
| surprise | Sorpresa | Surprise | Überraschung | Surprise |
| disgust | Asco | Disgust | Ekel | Dégoût |
| calm | Calma | Calm | Ruhe | Calme |
| trust | Confianza | Trust | Vertrauen | Confiance |
| anticipation | Anticipación | Anticipation | Erwartung | Anticipation |
| worry | Preocupación | Worry | Sorge | Inquiétude |
| frustration | Frustración | Frustration | Frustration | Frustration |
| relief | Alivio | Relief | Erleichterung | Soulagement |

For mood, use five ordered verbal options for pleasantness and one separate
option for a mixed experience. Save the chosen label as text. Show “Mixed”
separately from the midpoint, with custom input and the option to leave blank.

| Internal UI key | Spanish | English | German | French |
| --- | --- | --- | --- | --- |
| very_unpleasant | Muy desagradable | Very unpleasant | Sehr unangenehm | Très désagréable |
| unpleasant | Desagradable | Unpleasant | Unangenehm | Désagréable |
| neutral | Neutro | Neutral | Neutral | Neutre |
| pleasant | Agradable | Pleasant | Angenehm | Agréable |
| very_pleasant | Muy agradable | Very pleasant | Sehr angenehm | Très agréable |
| mixed | Mixto | Mixed | Gemischt | Mitigé |

### Research basis and product decision

- Scherer (2005) distinguishes event-focused emotional episodes from relatively
  sustained, diffuse mood. The APA definition also emphasizes the usual absence
  of a specific object for mood. Verduyn and Lavrijsen (2015) found substantial
  variation in emotion duration. Use event versus overall experience to help
  users orient themselves. Apply no duration threshold and allow the same
  wording in both fields if it describes the user's experience.
  [Scherer](https://www.unige.ch/cisa/application/files/6914/6720/3988/2005_Scherer_SSI.pdf),
  [APA Dictionary](https://dictionary.apa.org/mood),
  [Verduyn and Lavrijsen](https://ppw.kuleuven.be/okp/_pdf/Verduyn2015WELLA.pdf).
- Plutchik's wheel proposes eight categories, four pairs of opposites, intensity
  levels and combinations. Use the vocabulary as a starting point. Preserve
  simultaneous selection of any labels, including theoretical opposites. The
  University of Geneva's wheel is a separate self-report research instrument
  with emotion families, graded intensity and extra response options. It offers
  a useful example of choice and escape paths.
  [Plutchik](https://motricidadehumana.org/wp-content/uploads/2019/11/the_nature_of_emotions_plutchik_2001.pdf),
  [University of Geneva](https://www.unige.ch/cisa/gew?trk=public_post_comment-text).
- The Affect Grid measures self-reported affect along pleasantness and arousal.
  For Albada, borrow only the pleasantness dimension as an editorial reference.
  The verbal options above are a product design, without scoring, a validated
  instrument claim, or treating the existing energy field as measured arousal.
  [Russell, Weiss and Mendelsohn](https://emotiondevelopmentlab.weebly.com/uploads/2/5/2/0/25200250/russell_j.a._weiss_a.__mendelsohn_g.a._1989.pdf).
- Use a labeled list for regular entry. Prototype a wheel as an optional “Explore
  emotions” view of the same choices and selection state. A React/SVG prototype
  can map each sector to the existing string-list interaction. Compare label
  readability in four languages, keyboard use and time to select with the list.
  Keep a text equivalent and custom entry. Before copying any published artwork
  or instrument, check its reuse terms. Treat the wheel itself as optional scope.

### In-context help

- Add a question-mark button beside each label, with a field-specific accessible
  name. Open help on click, touch or keyboard activation. Keep help independent
  of hover timing and support closing with Escape and returning focus.
- Spanish seed text for Emotions: “¿Qué sentiste en esa situación o en ese
  momento? Puedes elegir varias palabras, escribir la tuya o dejarlo en blanco.”
- Spanish seed text for Mood: “¿Cómo te has sentido en general durante el periodo
  de esta entrada? Por ejemplo, hoy tu ánimo pudo ser agradable en general,
  aunque sintieras enojo en una conversación. Elige la opción más cercana o
  descríbelo con tus palabras.” Adapt the time phrase in a current check-in.

Done when the suggestion set, localized wording and accessible interaction are
reviewed. These are suggestions, never a closed native enum or validation list.

## 9.2 - Preserve existing data and language

Current inspected implementation:

- `src/components/journal/JournalForm.tsx`: `parseEmotionList` splits on commas,
  trims tokens and discards empty ones; initial state joins the existing list.
- `src/lib/types.ts` and native DTOs: `emotions: string[]` / `Vec<String>`;
  `mood_label` is nullable text. `energy_label` remains independent.
- `src-tauri/src/repos/journal_entry_repo.rs`: `emotions_json` stores the list as
  JSON TEXT, not comma-delimited SQL values. Baseline 001 already has these fields.
- `src-tauri/src/domain/validation.rs`: emotion strings must not be blank, but no
  fixed vocabulary is imposed. `journal_metadata.rs` also extracts marker fields;
  `export/markdown.rs` joins emotions for human-readable Markdown.

- [ ] Retain these SQL/API/native contracts. No migration, lookup table, enum,
  canonical English token backfill or historical normalization is required.
- [ ] Clicking a suggestion inserts its visible localized text as the user's
  chosen value. Internal catalog IDs are never substituted into saved content.
- [ ] Language switches update suggestions, labels and help only. Existing saved
  values and unsaved selected/custom values remain verbatim; Spanish `Alegría`
  remains `Alegría` when the interface switches to English. Choosing `Joy` later
  adds another explicit value; do not silently equate or translate the two.
- [ ] Preserve legacy values, order, duplicates, capitalization and mixed language
  when simply opening/saving an entry. Prevent exact duplicates introduced by new
  suggestion clicks without rewriting old duplicates or custom text.
- [ ] Preserve current comma tokenization for custom emotion entry. Explain that
  commas separate labels; do not promise support for a comma inside one label in
  this phase. Add no new punctuation restrictions to mood text.
- [ ] Keep all existing values visible/removable even when absent from the current
  catalog. Do not silently replace unknown values with an Other enum.
- [ ] Reuse the UI in collection templates where the template requests emotions
  or mood; serialize labels into that entry's own Markdown field via its adapter.
  No collection writes through Journal commands or becomes a Journal entry.
- [ ] Exports keep selected/authored labels; they are not translated by export
  locale. Cross-language aggregation/automatic synonym grouping is out of scope.

Done when an untouched existing entry round-trips without value changes and
selecting suggestions sends the exact current list/text payload shape.

## 9.3 - Shared frontend controls and integration

- [ ] Add a small UI-only catalog under `src/lib/` and reusable emotion/mood
  suggestion controls under `src/components/`. Expose controlled text/list values,
  callbacks, disabled state and accessible labels; do not embed persistence rules.
- [ ] Replace only the relevant Journal inputs in `JournalForm.tsx`; retain
  template identity/version, authored Markdown and export eligibility behavior.
  Keep `TemplateFieldRenderer.tsx` from rendering duplicate entry metadata fields.
- [ ] Add suggestion/help strings to `src/lib/i18n/locales/{en-US,es-ES,de-DE,fr-FR}.json`
  and typed keys in `src/lib/i18n/resources.ts`. Catalog values are application UI
  strings; saved labels remain user-selected content under the existing i18n rule.
- [ ] Support keyboard selection/removal, visible focus and screen reader state;
  do not distinguish selected suggestions by color alone. Preserve draft edits
  on rerender, locale switch and failed save.
- [ ] Use the same controls in PH 6's thought-record emotion section without
  imposing mood on a template that does not request it. Update the reviewer PDF
  only if revising its actual proposed fields; the UI catalog is not clinical approval.

Done when Journal creation/editing and collection template adapters can share
the interaction without shared persistence or automatic language conversion.

## 9.4 - Verification and handoff

- [ ] Update `JournalForm.test.tsx`, `journal.locale.test.tsx` and Journal new/edit
  page tests for suggestions plus custom values and unchanged API payloads.
- [ ] Cover empty values, multi-selection, single mood, removal, legacy unknown
  labels/duplicates and switching all four locales with a dirty draft.
- [ ] Cover help activation and dismissal by keyboard, focus return, the field's
  reference period, mixed mood distinct from neutral and simultaneous selection
  of any two emotion labels. Evaluate wheel usability only if prototyped.
- [ ] Cover `Alegría` remaining unchanged under English UI and export, alongside
  an explicitly added `Joy`. No historical synonym normalization occurs.
- [ ] Verify locale key parity and frontend typecheck/lint/format/tests/build.
  Use existing repository tests for unrestricted emotion persistence; add native
  tests only if native behavior changes. Run the applicable release gates in PH 7.
- [ ] Check the shared collection emotion control and draft/export behavior in
  PH 6 acceptance. Record actual checks in the dated changelog; keep all pending
  implementation/acceptance boxes open until there is evidence.

Done when suggestions improve entry without changing data shape, user wording,
language preservation or the Journal/Collections boundary.
