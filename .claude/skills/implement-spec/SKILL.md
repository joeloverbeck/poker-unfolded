---
name: implement-spec
description: "Deliver a ticketed spec covering code, documents or both."
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

Deliver the spec on a single **integration branch**. Follow [implementation scope, verification and closure](../../../docs/agents/issue-tracker.md#implementing-a-ticket-or-spec) throughout.

The tickets form a **task graph**. Its **frontier** contains the authorized tickets with no outstanding blockers.

Follow the owner's current subagent instructions. Delegate hands-on work, including debugging, to approved subagents with fresh context windows.

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

**Implementer subagents** should be run in the background where possible for maximum concurrency.

## Steps

1. Read the spec, tickets and comments. Identify the task graph, deliverables, verification required and authorized stages.

2. (optional) Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. Ensure the exploration subagent can save files - it should save its markdown notes in a directory outside the repo, accessible by all future subagents. This lets **implementer subagents** focus on implementation rather than exploration.

3. Create the integration branch. When draft publication is authorized, open a draft PR after the first merge in step 5. Link the spec and tickets with plain references.

4. Use a fresh **implementer subagent** for each ticket, each in its own worktree on its own branch. Point it to the [implementer brief](IMPLEMENTER-BRIEF.md) and name its ticket, spec, worktree, integration branch and notes folder. Each implementer subagent:
   - confirms its worktree is based on the integration branch before starting, and resets onto it if not;
   - implements and verifies the ticket per the tracker guide, using the [test-first loop](../tdd/SKILL.md) for executable changes;
   - checks whether the current integration branch tip is already an ancestor of its ticket branch. Merge the integration tip only if that check fails. Recheck the result and report the exact verified commit.

5. Once an **implementer subagent** completes, confirm the integration worktree is clean and its expected tip is current. If the verified ticket commit contains that tip, the coordinating agent can use `git merge --ff-only <verified-ticket-commit>` and recheck the integrated result. Otherwise, use an approved **merger subagent** to integrate the diverged branches, resolve any conflicts and verify the resulting revision before advancing.

6. Recheck the frontier and start newly unblocked work within scope. If work is blocked, report the remaining dependency and preserve the integration branch.

7. Review the integrated changes against repository standards and the spec in parallel, following the [review criteria](../code-review/SKILL.md). If fixes are needed, have one fresh **implementer subagent** address confirmed in-scope findings. Verify the final revision.

8. For an authorized PR, update its body and review evidence, reconcile closing references per the tracker guide and mark it ready when review passes. Complete any authorized merge and pull. Report the status of the whole spec, including any outstanding owner acceptance, even when delivery stops locally.

9. Clean up all **implementer subagent** worktrees.
