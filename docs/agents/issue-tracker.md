# GitHub Issues

Issues and specs live in GitHub Issues for `joeloverbeck/poker-unfolded`. Use the `gh` CLI for tracker operations.

GitHub Issues and pull requests own active work, readiness, priority and closure. The owner selects and activates bounded work. Read the [club foundation](../foundation/club.md) and follow the [engineering procedure](../foundation/engineering.md) and [art direction procedure](../../art/README.md) when applicable. Follow the repository constitution and the owner's authorization for tracker writes, implementation, publication and acceptance.

## Implementing a ticket or spec

An explicit owner request to implement a bounded ticket or spec activates that scope. Carry forward its limits, evidence and stop conditions. A whole-spec request covers its tickets as their dependencies clear. Ticket publication, a ready label and an empty blocker list describe readiness only.

Before starting, tell the owner how many work items have been completed since the last primary-path increment. The work records of the latest merged pull requests give the count. Give the new one in yours. At three or more, get the owner's `WORK-3` decision first. Offer a decision that names every ticket it covers, so that one answer serves them all, and record it in each issue it covers.

The owner does a retrospective follow-up after every implemented ticket. Size a budget with one follow-up per ticket. The two count as one work item (the owner's standing choice, 2026-12-24).

When the design settles on a mechanism that the ticket does not name, [search the family](../foundation/engineering.md#before-settling-a-spec-or-ticket) for it before building it. The ticket's own search came before the design. Read each match, and record the decision on the issue.

Read the head comments of the files first (`//!` in Rust, the opening `#` lines of a script), then only the part you are about to change. This is on trial since 2026-12-26: the retrospective on the next ticket says whether less had to be read twice, and takes the rule out if not.

A command that runs for minutes starts in the background, wrapped in `timeout`. A refused start shows at once there too. When nothing else is left to do meanwhile, end your turn: its completion notice wakes you where you left off. Every look at a command that still runs reads your whole context again.

Verify the deliverable the owner selected. Run `scripts/check` on the final candidate, and before the review also:

- `scripts/test-check`, after a change to `scripts/check` or to what it reads;
- `scripts/check-window --fast` and the journeys that the change touches, after a change to `window/`, to `scripted-evening/` or to what they use, as [the window's section of the README](../../README.md#checking-the-window) says;
- `cargo test --locked --test quotations -- --ignored`, when a comment of yours quotes an issue or a pull request.

The [long checks](../../.claude/skills/code-review/SKILL.md#the-long-checks) come once, after the review. Until then plant only the faults that are new.

Give each run that a sentence or figure will rest on an output file of its own, a test's failure before its fix included, and keep it until the merge.

- **Code** — Use test-driven development at the agreed public boundaries. Run focused tests and type checks as you work, then the full applicable suite. After a change in `src/` to betting, pots, showdowns, blinds or help, that includes the [second reading of the rules](../../README.md#the-game), which `scripts/check` leaves out. A test stops at its first failure, so give each case that the ticket names a test of its own, or a test that reports every case. Show that a test catches its fault with [`plant-fault`](../../README.md#planting-a-fault). The fault has to reach that test's own assertion: a game that gets stuck can fail a test before it compares anything. A test that you rewrite needs a fault again. When several tests fail, find that one in the log, as the others hide a test that can no longer fail.
- **Documents or research** — Check citations, source revisions and precedence. Independently derive calculations and reconcile examples with the rules and exceptions. Follow the [independent reading procedure](domain.md#checking-a-worked-hand) for a hand with answers withheld. Report unresolved interpretations. Skip executable scaffolding for prose.
- **Mixed work** — Apply both checks and verify the implementation against the cited source revision.

Carry out every authorized stage without asking again. A request to implement a ticket covers its pull request, the merge, pulling main, and closing the ticket once every point of its acceptance is met (the owner's standing choice, 2026-12-24). Where a point needs the owner's own acceptance, ask for that before the merge. When the merge changes what the window is built from, refresh the owner's program from main with the first two commands of [the window](../../README.md#the-window). For a whole spec or other work, the owner can include these stages in the request. For local work, report the branch and verified revision. When owner acceptance is due, state the concrete decision, the evidence already established, the artifact or action to inspect, and the expected owner effort. Link directly to the reviewable result, recommend a decision, and identify any unresolved source ruling separately with its consequences. Keep live client use and owner judgments within their own scope.

Bind acceptance to the accepted revision in the existing verification record or tracker, and link that record from the PR or issue. Keep approval and publication status there. Use stable wording in rules, examples and navigation links so the accepted decision-bearing content retains its exact identity through publication.

Use plain references such as `For #N` while work or acceptance remains. Use a closing reference only when closure is authorized and merging will satisfy all remaining criteria for that issue. Check the spec separately from each ticket. Before merging, verify the PR’s `closingIssuesReferences` against that set. Leave an issue open when a reading, playtest or owner decision is still due.

### Which tickets can start

For publication and individual tickets, [count open blockers](#conventions). Report a ticket as unblocked only when every blocking issue is closed. An individually activated ticket waits for those closures.

When the owner activates a **whole spec** on one integration branch, evaluate each open blocker separately. A technical prerequisite in the same spec can be satisfied on the branch while its issue stays open. Check that the current tip contains the verified prerequisite commit (`git merge-base --is-ancestor <commit> <tip>`) and verify the required behaviour there. Both checks must pass on the tip used to start the dependent ticket.

Start a remaining ticket only when all its dependencies are satisfied. External blockers still require closure. Explicit prerequisites such as a waiver, owner decision or required merge still apply. Keep GitHub dependencies intact and apply the usual closure criteria to each issue.

## Changing a foundation

The owner's direct request to change a foundation activates that change, and the pull request is its work artifact. Put the `WORK-1` record, any research record and the rule IDs read in the pull request body. Report there the work items completed since the last primary-path increment.

## Local handoffs

When an interview pauses or an agreed proposal awaits synthesis, keep one short Markdown note per topic in `local/handoffs/`. Create the directory on demand in this checkout. Git ignores it. Give the owner the absolute path. A fresh clone will not contain the note.

Include the base revision, relevant local changes, confirmed choices, agreed tests, remaining question and safe next step. Distinguish proposals from approvals. Keep private inputs, credentials and player data outside the checkout.

When the note carries a [family investigation](../foundation/engineering.md#before-settling-a-spec-or-ticket), list every checkout examined, private ones included, with its path and revision, and name the file and test behind each conclusion. A later ticket then rechecks only what moved. These pointers stay in the note: an issue or pull request takes the public-safe conclusion alone.

On resumption, check the relevant note against the current branch, changes and GitHub state. Revisit only decisions affected by drift.

After verifying publication, replace the local draft with the issue link. Retain the investigation evidence above, private material needed for pending decisions and any unpublished glossary changes (branch, commit and intended use). GitHub owns the spec and status. Keep the draft intact if publication is uncertain.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..."`. Use `--body-file` for multiline bodies.
- **Read an issue**: `gh issue view <number> --json number,title,body,labels,comments`.
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'` with appropriate `--label` and `--state` filters.
- **Make an issue a sub-issue of a parent**: `gh issue create --parent <parent> ...`, or `gh issue edit <parent> --add-sub-issue <child>` afterwards (`gh` 2.94+). Older `gh`: `gh api --method POST repos/<owner>/<repo>/issues/<parent>/sub_issues -F sub_issue_id=<child-db-id>` (database id, as in **Blocking** below). Without sub-issues, put `Part of #<parent>` at the top of the child body.
- **Blocking**: GitHub's **native issue dependencies**, the canonical, UI-visible representation. Add an edge with `gh issue create --blocked-by <n>,<n> ...` or `gh issue edit <child> --add-blocked-by <blocker>` (`gh` 2.94+). Older `gh`: `gh api --method POST repos/<owner>/<repo>/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-db-id>`, where `<blocker-db-id>` is the blocker's numeric **database id** (`gh api repos/<owner>/<repo>/issues/<n> --jq .id`, _not_ the `#number` or `node_id`). Where dependencies aren't available, fall back to a `Blocked by: #<n>, #<n>` line at the top of the child body. See [which tickets can start](#which-tickets-can-start) for whole-spec sequencing.
- **Count open blockers**: `gh api repos/<owner>/<repo>/issues/<n> --jq .issue_dependencies_summary.blocked_by` (open blockers only; 0 means there are no open dependency blockers). `gh issue view <n> --json blockedBy` also lists closed blockers, so filter it: `--jq '[.blockedBy.nodes[] | select(.state == "OPEN")] | length'`.
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Apply / remove labels**: `gh issue edit <number> --add-label "..."` / `--remove-label "..."`
- **Close**: post the explanation with `gh issue comment <number> --body "..."`, then `gh issue close <number>`. On an already-closed issue, `gh issue close --comment` drops the comment and still exits 0.
- **Check PR base**: run `scripts/check-pr-base` before opening or merging a pull request so local `scripts/check` covers live `origin/main`.

Infer the repo from `git remote -v`; `gh` does this automatically when run inside a clone.

File issues only into the user's own repo. Never file into `mattpocock/skills` (the repo these skills come from) unless the user owns it. In a fork, `gh` can default to the upstream parent, so before the first `gh issue create` of a session, check the target with `gh repo view --json nameWithOwner` and confirm it with the user if it is not their repo.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature requests; `/triage` reads this flag.)_

When set to `yes`, PRs run through the same labels and states as issues, using the `gh pr` equivalents:

- **Read a PR**: `gh pr view <number>`, then `gh pr view <number> --comments` (off a TTY, `--comments` prints only the comments, not the body), and `gh pr diff <number>` for the diff.
- **List external PRs for triage**: `gh api --paginate 'repos/{owner}/{repo}/pulls?state=open' --jq '.[] | select(.author_association | IN("OWNER","MEMBER","COLLABORATOR") | not) | {number, title, author: .user.login, author_association, labels: [.labels[].name]}'`.
- **Comment / label / close**: `gh pr comment`, `gh pr edit --add-label`/`--remove-label`, `gh pr close`.

GitHub shares one number space across issues and PRs, so a bare `#42` may be either: resolve with `gh pr view 42` and fall back to `gh issue view 42`.

## When a skill says "publish to the issue tracker"

Create a GitHub issue when the owner authorizes publication.

Confirm the target repository and check for an existing issue before creating one.

**Public evidence.** Before posting a public issue, comment or PR, check the draft and its links. Check each sentence that says *only*, *every* or *no other*, or that a test, check or document already covers something, against the run or search that shows it. Cite only public sources. When visibility is uncertain, check it with `gh repo view OWNER/REPO --json visibility`. Keep private evidence, names, paths and revisions with their owners. For a [family investigation](../foundation/engineering.md#before-settling-a-spec-or-ticket), give Poker's conclusion and the public evidence supporting it. Omit even anonymous rows about private repositories. Report any material evidence gap to the owner privately.

If the sandbox requires network approval, request it for the scoped GitHub command. After an uncertain write, check the tracker before retrying. Verify the resulting title, labels, parent and blockers against the proposal.

For a byte comparison, extract the body from JSON with `jq -j`. The CLI's `--jq .body` adds a newline to the output. This example uses Bash with the issue number and original body file in `number` and `body_file`.

```bash
set -o pipefail
gh issue view "$number" --json body | jq -ej '.body' | cmp - "$body_file"
```

For a child ticket using an existing family investigation, check the [scope and revisions](../foundation/engineering.md#before-settling-a-spec-or-ticket) and follow up on changed or newly relevant sources. Link from the child to the applicable evidence in the parent.

## When a skill says "fetch the relevant ticket"

Read it as in **Read an issue** above.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a single issue with **child** issues as tickets.

- **Map**: a single issue labelled `wayfinder:map`, holding the Notes / Decisions-so-far / Fog body. `gh issue create --label wayfinder:map`.
- **Child ticket**: an issue linked to the map as a GitHub sub-issue (see **Make an issue a sub-issue of a parent**). Where sub-issues aren't enabled, add the child to a task list in the map body and put `Part of #<map>` at the top of the child body. Labels: `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`). Once claimed, the ticket is assigned to the driving dev.
- **Blocking**: see **Blocking** under Conventions.
- **Frontier query**: list the map's open sub-issues with no assignee and no open blocker, in map order; recommend the first for the owner to activate. `gh api --paginate repos/{owner}/{repo}/issues/<map>/sub_issues --jq '.[] | select(.state == "open" and (.assignees | length) == 0 and .issue_dependencies_summary.blocked_by == 0) | "#\(.number) \(.title)"'`. Without sub-issues, read the children from the map's task list instead, and drop any with an assignee or an open issue in its `Blocked by` line.
- **Claim**: `gh issue edit <n> --add-assignee @me`, after the owner activates the work.
- **Resolve**: `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then add a context pointer (gist + link) under the map's `## Decisions so far` heading.
