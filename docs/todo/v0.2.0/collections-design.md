# Collections design basis

Status: owner direction recorded on 2026-12-15. Relationship shapes below are
engineering recommendations, not an applied schema or a completed clinical review.

## Confirmed product decisions

- Journal and Collections are independent domains. Shared editors, attachment
  services and export utilities do not merge their entities or workflows.
- Ship General, Therapy (initial CBT specialization), Learning (general), and
  Creativity collection types. Allow multiple collections of each type.
- Use versioned entry templates with stable section/field IDs independent of
  visible headings and interface language. Markdown is the authored content.
- Remove internal markers and machine metadata from individual and compendium
  PDFs without modifying stored source. Preserve user-authored comments/text.
- Reuse existing Tasks and Projects for execution. Entries provide the resource
  being worked on; they do not introduce another execution status system.
- Collections can belong to Goals. Projects can belong to Collections while
  remaining manageable from Projects and retaining their existing goal relation.
- Multimedia is required in 0.2.0 across Journal, Tasks, Projects and collection
  entries. Audio PDF output may be an attachment reference; transcription is deferred.
- Preserve old therapy entries as free-form reflection records, without
  forcing CBT classifications or structured fields onto existing prose.

## Entry and template contract

Use [PH 9 emotion/mood suggestions](./ph_09-emotion-and-mood-suggestions.md)
where templates request these values. Suggestions are localized optional text;
custom wording remains available. They are not native enums and do not change
Journal persistence or merge Journal and Collections. Existing/selected text is
never translated when the UI language changes.

Keep a common entry envelope (ID, collection ID, title, template ID/version,
timestamps, optional occurrence date, archive state) and canonical sectioned
Markdown. Do not keep independently editable JSON answers and Markdown copies.
Typed envelope fields and native validation still exist; avoiding one SQL table
per exercise does not remove domain contracts.

Template definitions contain stable IDs, localized labels/help, field kinds,
draft versus final validation, and Markdown serialization rules. Compose shared
controls first; use custom TSX where useful, with validation below IPC. Pin each
entry to an available historical template version. New versions affect new
entries; conversion of old entries requires preview and explicit action.

Prototype an English assignment and a thought record before fixing marker
syntax. Require source -> form -> source preservation of unaffected bytes,
unknown sections, repeated headings, nested Markdown and free text. Malformed
or missing markers must preserve readable/editable source with a warning.
Never use a global regular expression to delete arbitrary comments from exports.
Strip only recognized internal nodes in an export copy before Markdown parsing;
the current parser does not enable metadata blocks and warns on raw HTML.

## Relationships: minimize changes to execution tables

Current baseline: `projects` already has nullable `goal_id`; `tasks` has
`project_id`, `goal_id` and `parent_task_id`. Therapy has a separate
`therapy_task_references` table. Prefer extending this reference pattern over
embedding foreign IDs in Markdown, duplicating Tasks, or changing task ownership.

Candidate additions (names provisional until PH 6.2):

| Relation | Recommended first shape | Meaning |
| --- | --- | --- |
| Collection -> Goal | Nullable `collections.goal_id` FK | One optional primary goal per collection |
| Project -> Collection | `collection_projects(collection_id, project_id UNIQUE)` | One optional primary collection per project; many projects per collection |
| Entry <-> Task | `collection_entry_task_references(id, entry_id, task_id, relation, created_at, removed_at)` | Many-to-many explicit resource links; no task ownership change |

The one-goal and one-collection cardinalities are recommendations to validate,
not assumptions that the owner has already approved. Join tables keep existing
Task/Project DTOs and creation flows compatible. Collection membership can be
returned by a separate typed query, then added to UI view models deliberately.
Avoid a generic `(entity_type, entity_id)` relationship with no enforceable FK.

Create Task + resource link in one native transaction. Existing task completion,
deadline, effort, sessions and progress rules remain authoritative. Updating an
entry does not complete a Task; task completion does not rewrite its resource.
Unlinking never deletes either entity. Archive preserves references. Specify hard
deletion behavior and migrate historical nullable/removed task references before
choosing FK actions; do not silently lose reference history.

Collection membership is context, not a second progress path. Count eligible
leaf tasks once using the existing engine. Do not synthesize a second goal
relation or silently reparent a Project when its Collection has a Goal. Show
explicit project and collection goals separately if different; retain existing
project goal ownership unless the user changes it.

Native services must enforce same-workspace endpoints, duplicate-link prevention,
archived-target rules and valid references. Task/Project views may show a
collection badge and an explicit Open resource action. Private collection names,
entry titles and excerpts must not leak through these badges, backlinks, search,
goal views, progress explainers or generic exports. Use a generic private-resource
action where needed and resolve it only in the protected collection context.
Creating a general Task from therapy requires a user-reviewed neutral title;
never copy clinical prompts/content into general task fields automatically.

## Legacy reflection continuity

Preserve original collections where possible rather than merging everything
into one new collection. Classify existing therapy collections as reflection /
unspecified approach, using a free-form legacy template. Keep original IDs,
Markdown bytes, dates, language, archive state, task links and import provenance.
Existing records remain therapy-private even if displayed as General Reflection;
general content type must never downgrade privacy. Changing their visibility is
a separate explicit decision. Do not insert markers into old authored text merely
to make it look like a new structured entry. An optional later conversion needs
preview, source preservation and cancellation without writes.

## Initial catalog and clinical gate

- General: free-form entry and sectioned note.
- Learning: class note, concept explanation, assignment with prompt/work area
  and optional explicit Task link. No language specialization required yet.
- Creativity: brainstorm and design note (problem, alternatives, decision).
- CBT candidates: thought record, activity record and a therapy-specific free-form
  note for session topics/reflections. Reopening and reviewing an existing entry
  is a shared operation, not a separate between-session review entry type. Use the
  same specification structure for each template: purpose/use, explicit fields
  with expected content and examples, editing behavior, and review questions.
  Structured CBT wording, scales, appropriateness and
  final catalog remain pending psychologist review. No automatic diagnosis,
  treatment selection, outcome scoring or presumed positive emotional result.

The external Spanish reviewer PDF describes candidate behavior and collects
keep/change/remove/add feedback; it is not a clinical validation or a patient
record. Record anonymized design conclusions later, not reviewers' personal
details or patient examples in Git. Public sources are research references,
not permission to redistribute their worksheets verbatim.

## Acceptance to carry into the execution plan

- [ ] Independent Journal and Collections navigation, commands and export scopes.
- [ ] All four collection families, free-form drafts and pinned template versions.
- [ ] Marker-safe round trips and clean single-entry/compendium PDFs, including
  unknown/malformed markers and headings that resemble field labels.
- [ ] Transactional Task creation/linking, Project membership and Goal association;
  unchanged task ownership/cycles/leaf progress and cross-workspace rejection.
- [ ] Private references remain private across every general read/export path.
- [ ] Synthetic legacy upgrades preserve IDs, original source and reference history;
  reflection classification does not lower privacy.
- [ ] PH 8 attachments work in collection sections and all other authorized domains.
- [ ] Psychologist review outcomes resolve the initial CBT catalog before shipping
  reviewed structured exercises. Keep pending review visibly open.
