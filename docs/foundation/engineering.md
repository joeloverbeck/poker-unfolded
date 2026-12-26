# Engineering in the Unfolded family

Target Ubuntu desktop first, with Rust and Bevy. Keep poker rules independent of rendering and client processes. A fixed view can use shared card and chip presentation without requiring a navigable 3D room. Poker owns hand evaluation, betting, side pots, visibility, explanations, character policy and table layout. The [shared repository](https://github.com/joeloverbeck/unfolded-tabletop) supplies reusable mechanisms. A fresh checkout must work from declared dependencies without adjacent source trees.

Rust is the only general-purpose language for code we write here, including tools, checks, tests and prototypes. Bash scripts and GPU-specific code are also allowed. This rules out project scripts in Python, TypeScript and similar languages. It leaves external tools, dependency internals and data formats unrestricted by language.

## Before settling a spec or ticket

Apply this to **every feature spec and every implementation ticket**, including developer tools, checks, native testing and asset workflows. For a new visual direction, finish the [owner's design review and merge](../../art/README.md) before drafting either. The owner chooses among at least three alternatives made in both VectorCraft and FigCraft. Merge the visual decision by PR, pull main and verify it locally first.

1. State the observable need. Check the current shared repository and every current game in its [consumer guide](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/agents/consumers.md). The seven games before Poker are Arkham Unfolded, Netrunner Unfolded, Cuba Libre Unfolded, Baseball Highlights Unfolded, Campaign Unfolded and the two private games listed by the producer. Include later siblings. In the shared repository's checkout, [`scripts/consumers-grep`](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/scripts/consumers-grep) searches every game checked out beside it at its `origin/main` and prints the revisions, and `git grep` searches the shared code. Use authorized access and identify the actual main revisions examined.
2. Follow relevant matches through callers, tests and known limits. Include partial matches. Record the evidence and decision in the spec or ticket. A ticket can cite a still-current investigation after checking coverage and changes. The revisions examined are the record. Recheck a main that has moved since only when the ticket proposes adopting something shared. Group genuine misses briefly. Tell the owner about private repositories and inaccessible sources. The ticket leaves them out.
3. Use a suitable shared interface directly. Where siblings have common behavior, identify the mechanism to move upstream and the policy that stays local. If a capability is genuinely poker-specific, explain the difference. Resolve uncertainty or conflicting adoption requirements before duplicating an implementation. The same applies to a convenient check script or test harness.
4. Before a spec or ticket proposes adopting a shared mechanism, read the producer's [governance record](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/governance.md). Since 2026-12-26 it holds one standing `EVID-6` waiver from the owner: the owner's games may share a game-neutral mechanism once one game uses it and a second uses it or has an open ticket that needs it. An adoption needs no waiver, reassessment or record of its own. The limits that a Poker spec sets for itself still hold.

For card movement start with the shared card pile, shuffle, motion and queue. For agent play check the seat protocol, clients, agent players and transport, then inspect Campaign's client isolation and conversation pacing and Cuba Libre's seat ownership. For developer tooling start with shared pin checks, check recording and native capture. These are leads. Verify the actual path and missing behavior at the selected revisions.

## When extraction is warranted

Under the approved scope, coordinate linked work in the owning repositories. Each retains its own authority, checks and publication decisions. Identify all affected consumers. Test the shared candidate against their real paths before merge as the producer requires.

1. Implement and merge the shared change in unfolded-tabletop first. Pull its main, verify it and identify the immutable merged commit.
2. Migrate the originating games and other affected consumers that require changes through their own PRs. Move each pin with its adapter, replace the extracted copies, exercise existing behavior, merge, pull each main and verify the resulting revision. Keep a reversible change per consumer.
3. Only after those merges and checks pass may Poker Unfolded adopt the shared change. Link the permissible evidence, revisions and results. A failed migration keeps the dependent work blocked. No branch dependency or local copy as a shortcut.

Use one full merged Git revision across the shared packages, tools and required patches. Follow its current Bevy, wgpu and patch requirements and check the lockfile. Inspect its changelog and exercise the mechanism through the actual poker entry point. For example, test a hidden hand with real seat views and a later reconnection, and verify a changed shared behavior reaches the intended view.

## Limits of the founding decision

Founding consumed no exception. [Step 4 above](#before-settling-a-spec-or-ticket) governs every adoption since.

GitHub Issues and PRs alone track active work. Select the next bounded outcome with the owner. Name its user-visible result, budget including play sessions, evidence, stops and publication scope. Retain the constitutional default work limits. Keep private player data and client folders outside the tree. Before publishing, verify a clean checkout and the exact accepted changes. Development review, client use, owner play acceptance and publication have different consequences. A passing test cannot stand in for the owner's experience.

Applies `PURP-5`, `PURP-6`, `EVID-5` through `EVID-8`, `BOUND-2`, `AGENT-1`, `INT-1` through `INT-4`, `OPS-1`, `OPS-6`, `OPS-7`, `GOV-2`, `GOV-3` and `PUB-1`.
