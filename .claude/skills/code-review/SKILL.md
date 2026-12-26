---
name: code-review
description: "Review the changes since a fixed point (commit, branch, tag, or merge-base) along two axes: Standards (does the code follow this repo's documented coding standards?) and Spec (does the code match what the originating issue/spec asked for?). Runs both reviews in parallel sub-agents and reports them side by side. Use when the user wants to review a branch, a PR, work-in-progress changes, or asks to \"review since X\"."
---

Two-axis review of the changes since a fixed point the user supplies:

- **Standards**: does the code conform to this repo's documented coding standards?
- **Spec**: does the code faithfully implement the originating issue / spec?

Both axes run as **parallel sub-agents** so they don't pollute each other's context, then this skill aggregates their findings. Start every sub-agent with a fresh context window.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## Process

### 1. Pin the fixed point

Whatever the user said is the fixed point (a commit SHA, branch name, tag, `main`, `HEAD~5`, etc.). If they didn't specify one, ask for it.

The diff is `git diff --merge-base <fixed-point>` plus the untracked files (`git ls-files --others --exclude-standard`). List the commits, with their whole messages, with `git log <fixed-point>..HEAD`.

Before going further, confirm the fixed point resolves (`git rev-parse <fixed-point>`) and the diff is non-empty. A bad ref or empty diff should fail here, not inside two parallel sub-agents.

### 2. Identify the spec source

Look for the originating spec, in this order:

1. Issue references in the commit messages (`#123`, `Closes #45`, GitLab `!67`, etc.), fetched via the workflow in the tracker doc.
2. A path the user passed as an argument.
3. A spec file under `docs/`, `specs/`, or `.scratch/` matching the branch name or feature.
4. If nothing is found, ask the user where the spec is. If they say there isn't one, the final report says "no spec available".

Then list the accepted documents under `docs/foundation/` and `docs/rules/` whose requirements cover the changed behaviour. The diff usually edits none of them. A spec can lose one of their requirements, and a reviewer who reads only the spec cannot see that. They go to the **Spec** sub-agent with the spec, or alone when there is no spec.

### 3. Identify the standards sources

Search the repo for every file that documents how code should be written. When `CODING_STANDARDS.md` or `CONTRIBUTING.md` exists, it must be on the list.

On top of whatever the repo documents, the Standards axis always carries the **smell baseline** below: a fixed set of Fowler code smells (_Refactoring_, ch.3) that applies even when a repo documents nothing. Two rules bind it:

- **The repo overrides.** A documented repo standard always wins; where it endorses something the baseline would flag, suppress the smell.
- **Always a judgement call.** Each smell is a labelled heuristic ("possible Feature Envy"), never a hard violation. Like any standard here, skip anything tooling already enforces.

Each smell reads *what it is* → *how to fix*; match it against the diff:

- **Mysterious Name**: a function, variable, or type whose name doesn't reveal what it does or holds. → rename it; if no honest name comes, the design's murky.
- **Duplicated Code**: the same logic shape appears in more than one hunk or file in the change. → extract the shared shape, call it from both.
- **Feature Envy**: a method that reaches into another object's data more than its own. → move the method onto the data it envies.
- **Data Clumps**: the same few fields or params keep travelling together (a type wanting to be born). → bundle them into one type, pass that.
- **Primitive Obsession**: a primitive or string standing in for a domain concept that deserves its own type. → give the concept its own small type.
- **Repeated Switches**: the same `switch`/`if`-cascade on the same type recurs across the change. → replace with polymorphism, or one map both sites share.
- **Shotgun Surgery**: one logical change forces scattered edits across many files in the diff. → gather what changes together into one module.
- **Divergent Change**: one file or module is edited for several unrelated reasons. → split so each module changes for one reason.
- **Speculative Generality**: abstraction, parameters, or hooks added for needs the spec doesn't have. → delete it; inline back until a real need shows.
- **Message Chains**: long `a.b().c().d()` navigation the caller shouldn't depend on. → hide the walk behind one method on the first object.
- **Middle Man**: a class or function that mostly just delegates onward. → cut it, call the real target direct.
- **Refused Bequest**: a subclass or implementer that ignores or overrides most of what it inherits. → drop the inheritance, use composition.

### 4. Spawn both sub-agents in parallel

Issue both sub-agent calls together, wait for both reports, then aggregate them. Leave the checkout as it is until both have reported: the reviewers read it live.

The owner's standing choice in Claude Code (2026-12-20) is Opus, by the `opus` alias, at its usual effort for both reviewers. Launch them with that choice and say so. Ask first only to recommend a different model or effort.

Give both the files that the runs behind the text's figures wrote, and the scripts that made them. Tell them to check a figure there instead of repeating its run, because the implementer repeats it after the fixes.

**Standards sub-agent prompt** should include:

- Both diff commands, the commit list, and the pull request's text, drafted or open, when there is one.
- The list of standards-source files you found in step 3 and the smell baseline from step 3. Give the sub-agent the path to this skill and direct it to read the baseline if it can access the checkout. Otherwise paste the baseline in full.
- The brief: "Report, per file/hunk where relevant, (a) every place the diff violates a documented standard: cite the standard (file + the rule); and (b) any baseline smell you spot: name it and quote the hunk. Distinguish hard violations from judgement calls: documented-standard breaches can be hard, but baseline smells are always judgement calls, and a documented repo standard overrides the baseline. Skip anything tooling enforces. Then check that each sentence of the commit messages and of any pull request text you were given, and each comment and document sentence that the diff adds, or leaves beside changed code, is true of the code as it now is, and that each measured figure stands in the output of a run on it. `tests/quotations.rs` looks up what a Rust comment quotes from a document that it names, and `cargo test --locked --test quotations -- --ignored` what it quotes from an issue or a pull request. Run that, and compare every other quotation word for word with its source. Name each that fails, with the evidence and the smallest correction."

**Spec sub-agent prompt** should include:

- Both diff commands, the commit list, and the pull request's text, drafted or open, when there is one.
- The path or fetched contents of the spec, and the paths of the accepted documents from step 2.
- Each point of the spec that the implementer holds to be out of reach as written, with the reason. Ask for a way to meet it to the letter. The point goes to the owner only when the reviewer finds none.
- The brief: "Report: (a) requirements the spec asked for that are missing or partial; (b) behaviour in the diff that wasn't asked for (scope creep); (c) requirements that look implemented but where the implementation looks wrong; (d) requirements of the accepted documents that cover this behaviour and that neither the diff delivers nor the spec defers, item by item; (e) each sentence or figure the diff can put on the screen for which you cannot name a test that fails when it is wrong, and every fault you planted to find out, with its result, the minor ones too; (f) in any pull request text you were given, each claim about the spec that the diff and its evidence do not bear out; (g) when the diff corrects a fault, every other place that makes the same choice, with what it says or does when you run it for each case. Quote the line of the spec or document for each finding, and for (e) the line of the diff."

If there is neither a spec nor an accepted document to compare with, skip the Spec sub-agent and note this in the final report.

### 5. Aggregate

Present the two reports under `## Standards` and `## Spec` headings, verbatim or lightly cleaned. Do **not** merge or rerank findings, because the two axes are deliberately separate (see _Why two axes_).

End with a one-line summary: total findings per axis, and the worst issue _within each axis_ (if any). Don't pick a single winner across axes: that's the reranking the separation exists to prevent.

Send each commit of fixes by its hash to a reviewer as soon as it is made. One that adds a mechanism goes to the reviewer who raised the finding, and any other to the **Standards** reviewer. They read it once, with its message and comments, and the merge waits for them.

### The long checks

They come once, on the commit about which no reviewer has anything open, because a finding after them means another round:

- the whole `scripts/check-window`, after a change to `window/`, to `scripted-evening/` or to what they use;
- each list of `scripts/plant-faults` that its head calls for.

When one fails, repeat after the fix only the runs that the fix can reach. A journey that fails without a known cause has one that nobody has found yet, also when it passes the next time, and the merge waits for it. Before you play it again, slow the window down on purpose, as the diagnosis loop does with a [non-deterministic bug](../diagnosing-bugs/SKILL.md#non-deterministic-bugs). The lists `waking` and `late` in `scripts/plant-faults` show two ways.

### 6. The final text

When there is a pull request, send the **Standards** reviewer its final text and the files that the last runs wrote, once those are in. They check each sentence and figure that is new or changed since their report, against those files and the code. This can run beside the hosted check, and the merge waits for both.

## Why two axes

A change can pass one axis and fail the other:

- Code that follows every standard but implements the wrong thing → **Standards pass, Spec fail.**
- Code that does exactly what the issue asked but breaks the project's conventions → **Spec pass, Standards fail.**

Reporting them separately stops one axis from masking the other.
