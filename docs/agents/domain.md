# Domain docs

Poker Unfolded uses a single bounded context. Start with the [club foundation](../foundation/club.md), then read the [play](../foundation/play.md), [people](../foundation/people.md) and [engineering](../foundation/engineering.md) foundations as relevant to the work.

## Glossary and ADRs

Read the root `GLOSSARY.md` and relevant ADRs in `docs/adr/` when present. Use the glossary's terms in issues, specs, proposals and tests. Create the glossary when the first term is resolved and `docs/adr/` when the first ADR is needed. Surface conflicts with an ADR or foundation at the owning decision before relying on the proposed change.

## Checking a worked hand

The author derives the expected decisions and chip totals from the governing sources and house choices. Keep that key separate from the rules and staged questions. Both [the first spec](https://github.com/joeloverbeck/poker-unfolded/issues/3) and [its ticket](https://github.com/joeloverbeck/poker-unfolded/issues/4) already give away the results.

1. Give a fresh reader only the candidate rules and the inputs available at the current decision. Withhold the issue text, prior discussion, answer key, later events and other seats’ private cards. Check the brief and its links for spoilers. For an agent reader, follow the owner's model and effort instructions and start without inherited conversation.
2. Record the reader's choices, costs, visible facts and reasons before revealing the next action or card. Keep seat perspectives separate. At settlement ask for eligibility, awards, returns and final stacks.
3. Compare the recorded answers with the independent key. Report disagreements and missing premises against the exact draft. If the reader already saw the answers, label the result a consistency check and leave the independent reading outstanding. Keep the owner's judgment of clarity separate.
