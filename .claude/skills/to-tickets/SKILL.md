---
name: to-tickets
description: Break a plan, spec, or the current conversation into a set of tracer-bullet tickets, each declaring its blocking edges, published to the configured tracker (edges as text in one file per ticket locally, or native blocking links on a real tracker).
disable-model-invocation: true
---

# To Tickets

Break a plan, spec, or conversation into a set of **tickets**: tracer-bullet vertical slices, each declaring the tickets that **block** it.

The issue tracker and triage label vocabulary should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## Process

### 1. Gather context

Work from whatever is already in the conversation context. If the user passes a reference (a spec path, an issue number or URL) as an argument, fetch it and read its full body and comments.

For an existing spec, list all its children before drafting. Include any ticket the owner asked to retain, even if it is still unattached. Read each ticket’s state, body, comments, labels and dependencies. Match existing work to slices by what it delivers.

### 2. Explore the codebase (optional)

If you have not already explored the codebase, do so to understand the current state of the code. Ticket titles and descriptions should use the project's domain glossary vocabulary, and respect ADRs in the area you're touching.

Look for opportunities to prefactor the code to make the implementation easier. "Make the change easy, then make the easy change."

### 3. Draft vertical slices

Break the work into **tracer bullet** tickets.

<vertical-slice-rules>

- Each slice cuts a narrow but COMPLETE path through every layer (schema, API, UI, tests): vertical, NOT a horizontal slice of one layer
- A completed slice is demoable or verifiable on its own
- Each slice is sized to fit in a single fresh context window
- Any prefactoring should be done first

</vertical-slice-rules>

Give each ticket its **blocking edges**: the other tickets that must complete before it can start. An unblocked ticket is eligible for [owner activation](../../../docs/agents/issue-tracker.md#implementing-a-ticket-or-spec).

**Wide refactors are the exception to vertical slicing.** A **wide refactor** is one mechanical change (rename a column, retype a shared symbol) whose **blast radius** fans across the whole codebase, so a single edit breaks thousands of call sites at once and no vertical slice can land green. Don't force it into a tracer bullet; sequence it as **expand–contract**. First expand: add the new form beside the old so nothing breaks. Then migrate the call sites over in batches sized by blast radius (per package, per directory), each batch its own ticket blocked by the expand, keeping CI green batch to batch because the old form still exists. Finally contract: delete the old form once no caller remains, in a ticket blocked by every migrate batch. When even the batches can't stay green alone, keep the sequence but let them share an integration branch that all block a final integrate-and-verify ticket; green is promised only there.

Match every user story **and every implementation decision** of the source to the ticket that delivers it, and give that ticket an acceptance criterion for it. An implementer works from the ticket, so a decision that only the source holds gets lost. Go item by item: a decision that lists five things is delivered when tickets name all five. In each ticket, name what it delivers by number, as in "For stories 1–4 and 9 of #N, and its proposed answers 2 and 5". The draft is ready when no item is unmatched.

### 4. Quiz the user

Present the proposed breakdown as a numbered list. Show four things for each ticket.

- **Title** — a short descriptive name
- **Publication** — create, keep or update in place. Give the issue number and proposed changes for existing tickets.
- **Blocked by** — which other tickets must complete first, if any
- **What it delivers** — the end-to-end behaviour this ticket makes work

Ask the user:

- Does the granularity feel right? (too coarse / too fine)
- Are the blocking edges correct: does each ticket only depend on tickets that genuinely gate it?
- Should any tickets be merged or split further?

Iterate until the user approves the breakdown.

### 5. Publish the tickets to the configured tracker

Publish the approved tickets. **How** depends on the tracker `/setup-matt-pocock-skills` configured; the tickets are the same either way, only the shape of the blocking edges changes:

- **Local files** → write one file per ticket under `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01` in dependency order (blockers first). Each file's "Blocked by" lists the numbers/titles it depends on. Use the per-ticket file template below: one ticket per file, never a single combined file.
- **GitHub** → [publish](../../../docs/agents/issue-tracker.md#when-a-skill-says-publish-to-the-issue-tracker) in dependency order, blockers first. Recheck existing issues before writing or retrying. Run `scripts/ticket-coverage SPEC DRAFT.md...` on the final drafts, and `scripts/ticket-coverage SPEC` once they are published. It lists the numbered stories and proposed answers that no ticket names. Decisions without a number are still matched by reading. Reconcile intervening edits and create only missing tickets. Update approved fields in place, preserving issue numbers, comments and unrelated labels. When the source is an issue, add any missing child links. Use the tracker's native blockers or its documented fallback. Apply `ready-for-agent` to new or updated tickets unless instructed otherwise.

Read back each ticket. Check its number, title, body, labels, parent and full set of dependencies against the approved breakdown. Confirm existing comments survived. For the published **frontier**, report open tickets with [zero open blockers](../../../docs/agents/issue-tracker.md#conventions). Closed blockers still appear in the links. Ticket publication alone starts no implementation.

Leave the parent issue's title, body, labels and state unchanged, apart from approved child links. Record what the owner decided in the quiz in one comment on the parent. Post it before the tickets, so that they can link to it, and name in it each ticket that is not published yet and what that ticket waits for.

<local-ticket-template>

# <NN>: <Ticket title>

**What to build:** the end-to-end behaviour this ticket makes work, from the user's perspective, not a layer-by-layer implementation list.

**Blocked by:** the numbers/titles of the tickets that gate this one, or "None".

**Status:** ready-for-agent

- [ ] Acceptance criterion 1
- [ ] Acceptance criterion 2

</local-ticket-template>

<issue-template>

## Parent (optional)

The parent issue's title followed by its reference on the tracker.

## What to build

The end-to-end behaviour this ticket makes work, from the user's perspective, not layer-by-layer implementation.

## Acceptance criteria

- [ ] Criterion 1
- [ ] Criterion 2

## Blocked by

- A reference to each blocking ticket, or "None". Omit this section when blockers were set as native edges.

</issue-template>

In either form, avoid specific file paths or code snippets: they go stale fast. Exception: if a prototype produced a snippet that encodes a decision more precisely than prose can (state machine, reducer, schema, type shape), inline it and note briefly that it came from a prototype. Trim to the decision-rich parts, not a working demo, just the important bits.
