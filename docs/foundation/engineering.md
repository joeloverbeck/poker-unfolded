# Engineering in the Unfolded family

Target Ubuntu desktop first, with Rust and Bevy. Keep poker rules independent of rendering and client processes. A fixed view can use shared card and chip presentation without requiring a navigable 3D room. Poker owns hand evaluation, betting, side pots, visibility, explanations, character policy and table layout. The [shared repository](https://github.com/joeloverbeck/unfolded-tabletop) supplies reusable mechanisms. A fresh checkout must work from declared dependencies without adjacent source trees.

Rust is the only general-purpose language for code we write here, including tools, checks, tests and prototypes. Bash scripts and GPU-specific code are also allowed. This rules out project scripts in Python, TypeScript and similar languages. It leaves external tools, dependency internals and data formats unrestricted by language.

## Before settling a spec or ticket

Apply this to **every feature spec and every implementation ticket**, including developer tools, checks, native testing and asset workflows. For a new visual direction, finish the [owner's design review and merge](../../art/README.md) before drafting either. The owner chooses among at least three alternatives made in both VectorCraft and FigCraft. Merge the visual decision by PR, pull main and verify it locally first.

1. State the observable need. Check the current shared repository and every current game in its [consumer guide](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/agents/consumers.md). The seven games before Poker are Arkham Unfolded, Netrunner Unfolded, Cuba Libre Unfolded, Baseball Highlights Unfolded, Campaign Unfolded and the two private games listed by the producer. Include later siblings. Use authorized access and identify the actual main revisions examined.
2. Follow relevant matches through callers, tests and known limits. Include partial matches. Record the evidence and decision in the spec or ticket. A ticket can cite a still-current investigation after checking coverage and changes. Group genuine misses briefly. Report inaccessible sources as gaps. Keep private details, routes, identifiers and evidence with their owners. Use a public-safe conclusion here.
3. Use a suitable shared interface directly. Where siblings have common behavior, identify the mechanism to move upstream and the policy that stays local. If a capability is genuinely poker-specific, explain the difference. Resolve uncertainty or conflicting adoption requirements before duplicating an implementation. The same applies to a convenient check script or test harness.
4. Before a spec or ticket proposes adopting a shared mechanism, read the mechanism's row in the producer's [governance record](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/governance.md). Check the normal evidence, every waiver or extension that names the mechanism, and what ends it or calls for reassessment. Poker is the eighth game. Its [waiver](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/governance.md#poker-unfolded-waiver) covers `unfolded-random`'s fresh seed, generator, index and shuffle. The [planted-fault waiver](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/governance.md#planted-fault-waiver), which the owner accepted on 2026-12-21, covers `unfolded-dev-tools`' planted fault as Poker uses it for its probes, through the example `plant-fault`. Nothing else shared is covered. Campaign's scoped exceptions end at an eighth game for the mechanisms concerned, so another adoption by Poker can end one. Where evidence falls short, bring the owner the specific scope, reason, risk, allowance and expiry for one decision under `ADOPT-2`, covering Poker's adoption and each reassessment it triggers, before relying on an exception. Record any accepted decision with the affected repositories. No sibling waiver transfers automatically. The producer's governance and consumer records state an adoption only once it has happened, so plan a second pull request there for after Poker's merges.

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
