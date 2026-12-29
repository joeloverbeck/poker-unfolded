# Poker Unfolded

Read the [club foundation](docs/foundation/club.md) first. Follow [play](docs/foundation/play.md) for poker and help, and [people](docs/foundation/people.md) for characters, seat access and conversation. The owner accepts product decisions. Surface conflicts with an accepted foundation before changing direction.

Two decisions precede feature work.

1. Before drafting a spec, ticket or implementation plan whose result a screen will show, check the [art direction procedure](art/README.md). That includes work with no screen of its own, such as the game, because the chosen look decides which facts it must supply. For any new direction, run the study in the working session: commission at least three competent alternatives from Gemini and lay them out at playing size. Include motion where needed. The owner chooses. Merge the design PR, pull main and verify the selection locally **before** drafting affected work.
2. Every feature spec and ticket, including tooling, applies the [Unfolded investigation and adoption procedure](docs/foundation/engineering.md). Investigate the shared repository and all sibling games. Land and verify warranted shared changes and originating game migrations before using them here.

Order every image that has to be commissioned, whatever it shows, [through `scripts/next-picture`](art/README.md#ordering-pictures): you write the requests, the owner runs the command.

Add a test, check, script or instruction only for behaviour the ticket asks for or a fault the owner reported. A snag in an agent's own session earns none.

GitHub Issues and pull requests in `joeloverbeck/poker-unfolded` own active work. Keep implementation, live provider use, publication and owner acceptance within their separately authorized scopes. Follow the owner's current subagent instructions. Keep development sessions and tools isolated from player sessions.

## Agent skills

### Issue tracker

For tracker operations, a foundation change and resuming unfinished interviews or pending specs, see [GitHub Issues and local handoffs](docs/agents/issue-tracker.md).

### Triage labels

Use the five default triage roles. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout with a root `GLOSSARY.md` and `docs/adr/`. See `docs/agents/domain.md`.

### Constitution rules

Run `rule <ID>...` by itself, with no pipe, from this checkout (for example `rule PURP-3 WORK-1 EVID-5`). Give each batch of three or four IDs its own tool output. Check for truncation anywhere, even when the last line begins `**End of rules:**` and names every requested ID. Both the full text and that final line are required. If cut off, save that batch to a file and read it in smaller parts. If `rule` is missing, [install it](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/docs/testing.md#constitution-reader).

<!-- BEGIN PRINCIPLES-FOR-REPOS BOOTSTRAP 2026-11-28.1 -->
## Repository constitution

This repository adopts `docs/principles/principles-for-repos.md`, revision **2026-11-28.1**, and the modules below as binding. `CLAUDE.md` is the real root instruction file; `AGENTS.md` is its symlink.

Adopted modules: `fidelity.md`, `agency-simulation.md`, `search-adaptation.md`, `evaluators-scores.md`, `integration.md`, `longitudinal.md`.

### Mandatory reading

Reasonable doubt fires a trigger. Read the core's Modules table for applicability. A missing triggered module MUST be adopted under `ADOPT-1` before substantive dependent work. Read each applicable module's rules. Founding, material reorientation, adoption/reconciliation, and constitutional amendment require the complete adopted text: core and all adopted modules, plus any newly applicable module.

An exact quotation of a current-revision rule in a brief naming that revision satisfies the recipient's reading of that rule. Paraphrase, memory and earlier reading for another decision do not. The recipient reads anything else its own work triggers.

- Before accepting or activating work: read `PURP-3`, `WORK-1`, `WORK-2`, `WORK-3`, `WORK-5`, `EVID-5`, `OPS-1`, `OPS-4`, `AGENT-5`.
- Before using a test or other evidence for completion, adoption or expansion: read `EVID-3`, `EVID-4`, `EVID-6`, `REP-2`.
- Before merge, release or authoritative publication: read `AUTH-1`, `AUTH-2`, `AUTH-3`, `OPS-6`, `OPS-7`, `PUB-1`.
- Before founding, reorientation or selecting an outcome: read `PURP-1`, `PURP-2`, `PURP-4`, `GOV-1`.
- Before changing a foundation: read `GOV-1`, `AUTH-1`, `AUTH-2`, `ADOPT-1`, `ADOPT-2`.
- Before prerequisites, supply, substrate or a coordinated consumer iteration constrain work: read `PURP-5`, `PURP-6`, `WORK-6`.
- Before research or relying on an origin story: read `EVID-1`, `EVID-2`.
- Before broad exploration or a selected full sweep: read `EVID-7`.
- Before recurrent workflow adoption or manual evaluation, or when verification cost exceeds appetite or materially delays decisions: read `EVID-8`.
- Before narrowing accepted input or occurrence criteria: read `EVID-9`.
- Before interpreting meaning for a consequential decision: read `SEM-1`, `SEM-2`, `AUTH-3`.
- Before a representation, specification or structured prerequisite constrains work: read `REP-1`, `REP-2`, `REP-3`.
- Before adding or changing a capability or repository boundary: read `BOUND-1`, `BOUND-2`, `BOUND-3`, `BOUND-4`.
- Before dividing or mounting private content: read `BOUND-5`.
- Before composing or designing skills or semantic capabilities, or coordinating work across repositories: read `AGENT-1`, `AGENT-2`.
- Before a handoff, human wait or unattended continuation: read `AGENT-3`, `AGENT-4`, `WORK-3`, `WORK-5`, `OPS-4`, `OPS-7`.
- Before escalating missing inputs or uncertainty: read `AUTH-2`, `AUTH-3`, `AGENT-5`, `OPS-2`.
- Before repairing a test/review failure or starting exact review: read `OPS-3`, `OPS-5`.
- Before acting on consecutive real-input runs with no positive case: read `WORK-4`.
- Before creating work-control or governance surfaces: read `GOV-2`, `GOV-3`.
- Before adoption, reconciliation, waiver, specialization, identifier change or amendment: read `ADOPT-1`, `ADOPT-2`, `ADOPT-3`, `ADOPT-4`.

Record consulted IDs in the existing authoritative work artifact, not a compliance document. Bounded accepted work need not repeat readings or records until scope, premise, authority, publication set or triggered rule family changes.

### Authority and stop signals

Human intent → constrained proposal → checks → inspectable consequences → human acceptance → authoritative state. Human selection authorizes priority and bounded effort; it does not establish truth, fitness, reusability, demand or permission for unaccepted dependent work.

Stop discretionary expansion and read the controlling rules when inputs, oracles, lifecycle evidence or no-match outcomes are missing; an essential consumer handoff remains untested; claims outrun evidence or burden exceeds appetite; presentation, scores, replay or compliance substitute for a different claim, hide failed requirements or obscure causal credit; capability, boundary, fan-out, non-convergence or terminal-decision limits arise; or authority conflicts or a human request would transfer technical investigation to the human. Use the routes above and applicable modules.

If required text cannot be located or read, substantive work is unauthorized. Preserve potentially applicable safeguards while investigating. `AGENT-5` reserves only the human remainder; ordinary implementation uncertainty permits governed investigation and reversible work.
<!-- END PRINCIPLES-FOR-REPOS BOOTSTRAP 2026-11-28.1 -->
