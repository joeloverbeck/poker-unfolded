---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
---

Implement the work described by the user in the spec or tickets.

If the user passes a ticket reference, fetch it (and its spec, if any) from the issue tracker and state its title before starting. If the reference is ambiguous, ask.

Follow [implementation scope and verification](../../../docs/agents/issue-tracker.md#implementing-a-ticket-or-spec) for code, documents or mixed work. For code, use the [test-first loop](../tdd/SKILL.md) at the agreed boundaries.

Once done, commit your work to the current branch. When a pull request will follow, draft its text in a scratch file before the review, with a gap for the results of the final checks.

Review the session's commits and that draft against repository standards and the requested work in parallel, following the [review criteria](../code-review/SKILL.md) and the owner's subagent instructions. Commit confirmed in-scope fixes on top, reword an unpushed commit message that failed, correct the draft, verify the final revision, and have the draft's final text read again as those criteria say. Complete the authorized delivery steps and report what remains open.
