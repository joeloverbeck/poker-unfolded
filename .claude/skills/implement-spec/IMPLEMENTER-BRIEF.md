# Brief for an implementer subagent

Your launch prompt names your ticket, the spec, your worktree, the integration branch and the notes folder. Where it differs from this brief, the prompt wins.

## Limits

- Work on your ticket alone, inside your worktree. Commit on your ticket branch. The coordinating agent pushes, posts, opens the pull request and merges.
- Everything you commit is public. Leave out personal paths, private repositories and their details, and the notes folder.
- Implementation judgement is yours under `AGENT-5`. When the ticket is wrong about the code and its promise still holds, decide, proceed and list it in your report.
- Stop and report at once when:
  - the accepted rules give no ruling: name the competing outcomes, the evidence and the ruling you recommend;
  - the ticket's promise would have to change, or an accepted rule file would;
  - the work needs something the spec leaves out, or a change in shared code;
  - a stop of `OPS-4` is reached.

## Read first

1. `CLAUDE.md` in your worktree, and with `rule` the constitution rules that your work triggers, `OPS-4` among them.
2. The spec and your ticket with their comments, and the accepted documents under `docs/foundation/` and `docs/rules/` whose requirements cover it. If the ticket and spec both miss one of those requirements, report it.
3. `GLOSSARY.md`, the [test-first loop](../tdd/SKILL.md) and [implementing a ticket or spec](../../../docs/agents/issue-tracker.md#implementing-a-ticket-or-spec).
4. The notes that earlier implementers left, and the commits on the integration branch.

## Working

- Before the first change, confirm that your worktree is based on the integration branch. If it is not and holds no commits of its own, reset it onto that branch.
- For executable changes, test first, one slice at a time, through the public interface that the spec names. Take each expected value from the accepted rules or their answer key and cite the place. The game's own output is never the source.
- When a new test passes on its first run, [plant the fault](../../../README.md#planting-a-fault) that it is there to catch, and see it fail.
- Name types, functions and tests in the glossary's words.
- Build what the ticket needs and no hook for a later one.
- Implementers share one memory limit. The owner's setup refuses a build while another runs, and native runs of the window queue for one shared lock. Start each long command in the background, wrapped in `timeout`. A refused start shows at once. When nothing else is left to do meanwhile, end your turn: the command's completion notice wakes you where you left off. Every look at a command that still runs reads your whole context again.
- Change files with Edit or Write, each in a call of its own.
- Put scratch work in one folder from `mktemp -d`, and at the end delete that folder by its name. Others keep files in the same temporary folder.
- Commit in steps that can be reviewed, with messages that say what changed and why.

## Before you report

1. When `git merge-base --is-ancestor <integration-branch> HEAD` fails, merge the integration branch and keep both sides' intent.
2. On the final commit with a clean tree, run `scripts/check`, and after a change to it or to what it reads `scripts/test-check` too. After a change to `window/`, to `scripted-evening/` or to what they use, run `scripts/check-window --fast` and play the journeys that the change touches, as [the window's section of the README](../../../README.md#checking-the-window) says. When a comment of yours quotes an issue, run `cargo test --locked --test quotations -- --ignored`. The [long checks](../code-review/SKILL.md#the-long-checks) come after the review. Until then plant only the faults that are new.
3. Leave `notes-<ticket>.md` in the notes folder with what a later implementer needs and cannot find in the code or commits.
4. Report in under 50 lines:
   - the verified commit, from `git rev-parse HEAD`, and the result of the check;
   - each acceptance criterion as met, partly met or not met, with the test that shows it;
   - each interpretation you made, with the rule text behind it;
   - where the ticket was wrong, and what is unproven or failed;
   - the constitution IDs you read.
