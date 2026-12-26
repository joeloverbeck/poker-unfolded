---
name: implement-spec
description: "Deliver a ticketed spec covering code, documents or both."
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

Deliver the spec on a single **integration branch**. Follow [implementation scope, verification and closure](../../../docs/agents/issue-tracker.md#implementing-a-ticket-or-spec) throughout.

The **frontier** contains the remaining authorized tickets that [can start on the current integration tip](../../../docs/agents/issue-tracker.md#which-tickets-can-start).

Follow the owner's current subagent instructions. Delegate hands-on work, including debugging, to approved subagents with fresh context windows.

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

**Implementer subagents** should be run in the background where possible for maximum concurrency.

## Steps

1. Read the spec, tickets and comments. Identify the task graph, deliverables, verification required and authorized stages.

   Before creating worktrees, check the originating checkout’s [local handoff](../../../docs/agents/issue-tracker.md#local-handoffs) and local glossary changes. Verify the integration base by commit against the authorized scope. Compare its glossary with any unpublished terms. Keep out-of-scope commits separate and point implementers to the agreed terms in the spec.

   For a pending decision, reconcile any private evidence with the public proposal. Keep private details with their owners. If required evidence is missing or stale, report the gap privately and hold the dependent work.

2. (optional) Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. Ensure the exploration subagent can save files - it should save its markdown notes in a directory outside the repo, accessible by all future subagents. This lets **implementer subagents** focus on implementation rather than exploration.

3. Create the integration branch from the verified base. When draft publication is authorized, open a draft PR after the first merge in step 5. Link the spec and tickets with plain references.

4. Use a fresh **implementer subagent** for each ticket, each in its own worktree on its own branch. Tell it to follow the [implementer brief](IMPLEMENTER-BRIEF.md), and name its ticket, spec, worktree, integration branch and notes folder. The step is done when it reports the exact verified commit. A notice that it stopped while a command of its own still runs is no report: it waits, and the end of that command wakes it.

5. Once an **implementer subagent** completes, confirm the integration worktree is clean and its expected tip is current. If the verified ticket commit contains that tip, the coordinating agent can use `git merge --ff-only <verified-ticket-commit>` and recheck the integrated result. Otherwise, use an approved **merger subagent** to integrate the diverged branches, resolve any conflicts and verify the resulting revision before advancing.

6. Recheck [each dependency on the integrated revision](../../../docs/agents/issue-tracker.md#which-tickets-can-start) and start newly unblocked work within scope. If work is blocked, report the remaining dependency and preserve the integration branch.

7. Bring an open PR's body up to date, with a gap for the results of the final checks. Review it and the integrated changes against repository standards and the spec in parallel, following the [review criteria](../code-review/SKILL.md). If fixes are needed, have one fresh **implementer subagent** address confirmed in-scope findings. Verify the final revision, with the long checks when the review criteria call for them.

8. For an authorized PR, update its body and review evidence, have the final text read again as the review criteria say, reconcile closing references per the tracker guide and mark it ready when review passes. Complete any authorized merge and pull. Report the status of the whole spec, including any outstanding owner acceptance, even when delivery stops locally.

9. Clean up all **implementer subagent** worktrees.
