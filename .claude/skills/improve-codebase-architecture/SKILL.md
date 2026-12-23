---
name: improve-codebase-architecture
description: Review module depth in a visual HTML report, then discuss a design or investigate a finding for a possible ticket.
disable-model-invocation: true
---

# Improve Codebase Architecture

Surface architectural friction and propose **deepening opportunities**: refactors that turn shallow modules into deep ones. The aim is testability and AI-navigability.

This command is _informed_ by the project's domain model and built on a shared design vocabulary:

- Use the [codebase design vocabulary and principles](../codebase-design/SKILL.md) for **module**, **interface**, **depth**, **seam**, **adapter**, **leverage** and **locality**.
- The domain language in `GLOSSARY.md` gives names to good seams; the **accepted decisions** that step 1 names are ones this command should not re-litigate.

## Process

For a follow-up on a finding from an existing report, go straight to step 3.

### 1. Explore

**Scope before you scan: YAGNI.** Deepening a module pays off by making future changes to it easier, so put extra weight on the parts of the codebase that have recently changed. Decide *where* to look before you look:

- If the user named a direction (a module, a subsystem, a pain point), take it, and skip the inference below.
- Otherwise, walk back a good stretch of the commit history (`git log --oneline`) to find the codebase's hot spots, the files and areas that keep coming up, and let those paths pull your attention first. If the changes are scattered with no clear hot spot, widen the net.

Read the project's domain glossary (`GLOSSARY.md`) and the **accepted decisions** in the area you're touching first: ADRs in `docs/adr/`, the spec issue the code was built from, the review outcomes on the pull request that delivered it, and any lead an earlier review left in the [local handoffs](../../../docs/agents/issue-tracker.md#local-handoffs).

Follow the owner's subagent instructions before launching one read-only explorer with fresh context. The owner's standing choice in Claude Code (2026-12-21) is Opus, by the `opus` alias, at its usual effort for the explorer. Launch it with that choice and say so. Ask first only to recommend a different model or effort. Give the explorer the accepted decisions. Trace actual callers and tests. Look for friction.

- Where does understanding one concept require bouncing between many small modules?
- Where are modules **shallow**, with an interface nearly as complex as the implementation?
- Where have pure functions been extracted just for testability, but the real bugs hide in how they're called (no **locality**)?
- Where do tightly-coupled modules leak across their seams?
- Which parts of the codebase are untested, or hard to test through their current interface?

While the explorer runs, read the accepted decisions. When it reports, re-run its probes and open source only at the lines the report will cite.

Apply the **deletion test**. If removing a module eliminates complexity, it may be a pass-through. If removal spreads knowledge back across its callers, explain what it already hides. Recommend deepening only when you can name what callers still have to know and how moving that responsibility would improve locality or leverage.

Where practical, probe suspected behavior through the existing interface. Record the revision, input, expected result and its source, then compare the unmodified baseline with a focused variation. Make edits in one disposable checkout, and keep it with its build folder until the session's last follow-up is done. Check why a command failed. Mark what you inferred from source and what remains untested. Say that a test covers a behavior only after a [planted fault](../../../README.md#planting-a-fault) made that test fail.

Separate a **defect** that breaks a documented promise from a **coverage gap** where an additional check would help. Either can warrant a local fix while the module stays intact.

### 2. Present candidates as an HTML report

Before writing, check every finding against the accepted decisions and the open issues, as check 1 of step 3 does. Each card, defect and coverage gap ends with its **Next step** in one full sentence: a new ticket, a comment on a named issue, a lead for a named spec, or none, and what would change that. A finding whose next step is none gets no card: list it with what to keep.

Write a single HTML file to `<tmpdir>/architecture-review-<timestamp>.html` outside the repo. Use `$TMPDIR`, falling back to `/tmp` (or `%TEMP%` on Windows). Follow the [report format and delivery checks](HTML-REPORT.md).

The report uses **Tailwind via CDN** for layout and styling, and **Mermaid via CDN** for diagrams where a graph/flow/sequence reliably communicates the structure. Mix Mermaid with hand-crafted CSS/SVG visuals: use Mermaid when relationships are graph-shaped (call graphs, dependencies, sequences), and hand-built divs/SVG when you want something more editorial (mass diagrams, cross-sections, collapse animations). Each candidate gets a **before/after visualisation**. Be visual.

For each candidate, render a card with:

- **Files**: which files/modules are involved
- **Problem**: why the current architecture is causing friction
- **Solution**: plain English description of what would change
- **Benefits**: explained in terms of locality and leverage, and how tests would improve
- **Before / After diagram**: side-by-side, custom-drawn, illustrating the shallowness and the deepening
- **Recommendation strength**: one of `Strong`, `Worth exploring`, `Speculative`, rendered as a badge

List defects and coverage gaps separately with their evidence. If no refactor is warranted, say so and explain what to keep. End with a **Top recommendation**, which may be to leave the architecture alone.

**Use GLOSSARY.md vocabulary for the domain, and the `codebase-design` skill's vocabulary for the architecture.** If `GLOSSARY.md` defines "Order," talk about "the Order intake module," not "the FooBarHandler," and not "the Order service."

**ADR conflicts**: if a candidate contradicts an existing ADR, only surface it when the friction is real enough to warrant revisiting the ADR. Mark it clearly in the card (e.g. a warning callout: _"contradicts ADR-0007, but worth reopening because…"_). Don't list every theoretical refactor an ADR forbids.

Leave interface design for follow-up. After delivering the report, if there are findings to choose from, name the ones you recommend and offer to explore them all in one go, filing what is warranted.

### 3. Follow the owner's request

**Delegated investigation.** “Explore this. If warranted, create a ticket” delegates the filing decision. Start with the named finding and recheck the evidence against current code, callers, tests and tracker history. Reuse earlier results where the revision, inputs and relevant conditions still match.

1. If existing work covers it, link to that work. If the evidence does not justify a change, explain why and what would change the decision. In either case, stop without filing.
2. Before drafting a warranted ticket, follow the [Unfolded investigation and adoption procedure](../../../docs/foundation/engineering.md#before-settling-a-spec-or-ticket). State the smallest useful change, reproduction or baseline, acceptance cases and limits. Put small fixes that share a check run, such as one whole `scripts/check-window`, in one ticket, each with its own acceptance cases.
3. When filing is authorized, [publish and verify the issue](../../../docs/agents/issue-tracker.md#when-a-skill-says-publish-to-the-issue-tracker) and return its link. Otherwise report the recommendation. Stop there. Implementation requires separate activation.

An outcome without a ticket still gets a record where its next reader will look: a comment on the issue that covers it, posted once the owner authorizes it, or a lead in the [local handoffs](../../../docs/agents/issue-tracker.md#local-handoffs) for the spec it waits for. Give the revision checked and what would make a ticket due.

**Design discussion.** Use the [grilling](../grilling/SKILL.md) and [domain modeling](../domain-modeling/SKILL.md) guidance when the owner requests discussion or a decision only they can make remains. Resolve technical facts first. Discuss the relevant constraints, dependencies, seam and surviving tests.

Side effects happen inline as decisions crystallize:

- **Naming a deepened module after a concept not in `GLOSSARY.md`?** Add the term to `GLOSSARY.md`. Create the file lazily if it doesn't exist.
- **Sharpening a fuzzy term during the conversation?** Update `GLOSSARY.md` right there.
- **User rejects the candidate with a load-bearing reason?** Offer an ADR, framed as: _"Want me to record this as an ADR so future architecture reviews don't re-suggest it?"_ Only offer when the reason would actually be needed by a future explorer to avoid re-suggesting the same thing; skip ephemeral reasons ("not worth it right now") and self-evident ones.
- **Want to explore alternative interfaces for the deepened module?** See [Design it twice](../codebase-design/DESIGN-IT-TWICE.md) and follow the owner's subagent instructions.
