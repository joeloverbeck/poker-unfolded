# House rules and worked results

For [spec #3](https://github.com/joeloverbeck/poker-unfolded/issues/3) and [ticket #4](https://github.com/joeloverbeck/poker-unfolded/issues/4). The owner accepted the exact rules and worked results on 2026-12-20 as the prerequisite for later implementation. Read the [rules](house-rules.md) and the short explanation below. To solve the hand first, use [the staged questions](first-hand.md) before reading the explanation. The detailed [key](worked-answers.md) and recorded observations are available for inspection.

## Why your nine stopped playing

You started with A♣ 9♦. On the flop A♥ J♠ 6♣, you have a pair of aces with jack, nine and six beside it. You bet 20. B can only raise to 30 by putting the last of B's chips in. The increase is 10, which is too small to reopen raising for you. C has yet to act and can raise to 50 or more, but calls. D folds. You call the extra 10 and have 168 left.

The turn K♦ pushes the six out of your best five. You're still on a pair of aces with king, jack and nine. You bet 80. C can only call for 68, and the unused 12 comes back to you. You now have 100 left. The cards of B and C are still private.

The river 6♠ gives you two pair. Your best five are **A A 6 6 K**. Everyone can use those two sixes. At showdown C shows A♦ 8♣ and has the same five ranks. On the turn your nine would have beaten C's eight after matching the aces, king and jack. The two pairs and shared king now play for both of you.

| Pot | What went in | What you win |
| --- | --- | --- |
| Side, 136 | Your 68 and C's 68, above B's all-in stake | You and C each receive 68. |
| Main, 98 | 32 each from you, B and C, plus D's folded 2 | B shows 6♥ 5♥. Three sixes beat two pair, so B receives 98. |

You finish at 168 (100 + 68). B has 98, C has 68 and D has 198. All 532 opening chips are accounted for. The returned 12 was part of your uncalled bet. The club did not award it as winnings. D's cards never appear. The hand improved while your private nine ceased to count, and the opponent with three sixes was eligible for only the main pot.

## Verification against the draft

On 2026-12-20 the author verified the three external snapshots match the source digests in [the rules](house-rules.md#boundaries-and-source-identity). RRoP provisions, the expressly selected cash-house choices and separate chip arithmetic produced the [key](worked-answers.md) before the blind reading. Pagat's side-pot and no-limit examples corroborated the calculations. The parent spec's family investigation still applies to this documentation scope. No shared or sibling mechanism supplies a poker rule oracle.

The coordinating agent gave a fresh reasoning-agent reader (`blind_reader`, GPT-6.2 Sol, xhigh, with no inherited conversation) only the exact rules text and consecutive question stages, withholding the issues, foundation example, future events, answers and other members' private cards. The reader answered each stage before receiving the next. The seven stages followed A's perspective, plus public decisions and amounts for other seats. The author separately reconstructed the other seats' private views in the key. The reader received alternate showdown cards only after the original hand and used the same earlier observations for both; D's private cards were never sent. This is a document-reading check with an independent arithmetic/source key, not a played poker session or an implementation test.

These SHA-256 values bind what was tested and what changed after the reading.

| File | Blind draft (or key before reading) | Accepted candidate at `c87ff1d` |
| --- | --- | --- |
| `house-rules.md` | `5292622f2d94caeca7ce27ab60d7b39d19a3c5364f3d462e25498fabe2d24c0c` | `73de88e8d078a3c68e3345d35a70034f3111495f4744cda95cc1ec61c0868bb5` |
| `first-hand.md` | `72eb4d32f31cb30e02965936144d27bcc0e3e7f74f3efb6a593bc1adc4daa44b` | `d61e44823c73fbf8166b25a433c2408aa0b7e0c515e631b1bd91f475d4674acd` |
| `worked-answers.md` | `6d21409360723bd41f23919a8e0fc451760ffa753e713e2cac042b249564d846` | `9a4578dd33cf54ca88eaf844d6d368276a64270414abba9aeafceff3b2b5a15e` |

For publication, the acceptance sentence in `house-rules.md` was updated to record the owner's decision. Its published SHA-256 is `6f57ccd21b3b4f41b7ded7e89ac474d12c44d31e9d9fe4da8a5197c6e4ba7c8b`. On 2026-12-28 the words "and prices" were taken out of its sentence on what Help describes, as the owner accepted in [issue #132](https://github.com/joeloverbeck/poker-unfolded/issues/132), and its SHA-256 is now `377284fba7335f534650497e25546281a6c63a333a2f56d7cbff7d804b7afc37`. The staged questions and answer key retain their accepted-candidate digests.

### Recorded observations

The reader derived the following before comparing with the key. All intended decisions and chip totals agreed. Amount ranges below are to-totals, and stacks are ordered A/B/C/D where applicable.

| Stage | Observed result |
| --- | --- |
| 1 | Pot 3, stacks 199/30/100/200, C first with fold, call 2 or raise 4–100. A has mixed-suit unpaired ace and nine. |
| 2 | Pot 7 before A, A may fold, call 1 more or raise 4–200. B can check or raise 4–32. Question about folding when checking is legal. Completed pot 8, stacks 198/30/98/198. |
| 3 | A plays A A J 9 6, can open 2–198. Stronger possible ace holding identified. B can fold, call 20 or raise all-in to 30. C may fold, call 30 (68 behind), or raise 50–98. D may fold, call 30 or raise 50–198 if C calls. |
| 4 | Pot 88 and commitments 20/30/30/0, stacks 178/0/68/198. A may call 10 or fold. Raise to 50 rejected; help/edit/dialogue/pause/reconnect/boast/duplicate do not change poker state or reveal cards. Valid call yields pot 98 and stacks 168/0/68/198. |
| 5 | A plays A A K J 9, six displaced. Q and T could make a rival straight, C's actual holding unknown. A can open 2–168; C folds or calls 68 all-in. Gross pot 246, return 12, pot 234. Stacks 100/0/0/198 and contributions 100/32/100/2. Main 98 (A,B,C), side 136 (A,C), runout without further decisions. |
| 6 | A plays A A 6 6 K, jack and nine displaced. Others may use sixes too. Outcome unknown before reveal. A/B/C reveal together, D and burns stay hidden. |
| 7 | A and C tie side pot, 68 each. B plays 6 6 6 A K to win 98 main. Retrospective turn comparison gives A's nine precedence over C's eight. Final 168/98/68/198 totals 532. Revisiting flop reproduces its explanation. D sees public cards, actions, awards and revealed A/B/C plus D's own cards. Owner help remains private. |
| Alternate B | Q♥ 5♥ disclosure gives B 6 6 A K Q, losing to both A and C. Each receives 49 main and 68 side, return of 12 unchanged. Closing 217/0/117/198 totals 532. Earlier A observations identical with fixed actions/board. |
| Concealed D variant | A's earlier and later view does not include D's private holding. With the same public events the input is identical, and D's own private input varies. The author-side projections include changed D cards and B's alternate ranks; neither the reader nor any other seat received D's cards. |

| Short case | Observed result |
| --- | --- |
| Cumulative all-ins | At 40, A fold/call 20/raise 60–100, C fold/call 10 if A calls. Round commits 40/30/40/40 = 150, stacks 60/0/60/0. At 39, A fold/call 19 and C fold/call 9, commits 39/30/39/39 = 147, stacks 61/0/61/0. |
| Incomplete opener | C fold/call 1/raise 3–50. After two calls A fold/call 1 only. After C raises to 3 and D calls, A may raise by 2 or more (maximum conditional on A's own unspecified stack in draft). |
| Short blind | B posts 1 all-in, C must call 2 or fully raise to at least 4. Contributions 2/1/2/2 pot 7, stacks 18/0/18/18. Main 4 all eligible, side 3 A/C/D. |
| Low straight | Six-high beats wheel, B receives 4, final A 18, B 22. |
| Board and odd split | Royal flush on board. C folded, A gets 8 and B 7 of the 15. Closing 23/22/15. Reader inferred free fold was legal. |
| Fold win | Return 1 to B and award 2, final A 19, B 21. Cards stay hidden. |
| Departures | B leaves: C big blind, B's seat no small blind, A button. A leaves: C big blind, B small blind, A's seat dead button. C/D leave: B button and small blind, A big blind, pot 3, stacks B 19/A 18, B first preflop and A first later, next button A if funded. B/C leave with neither remaining member having posted a big blind: D big blind, A button and small blind. |
| Buy-ins | 200 + 163 + 200 = 563 paid, 240 returned, net −323. Prior results preserved. |

### Two clarifications

1. The reader inferred that a fold may be chosen at a free check but flagged uncertainty. RRoP §3 Dead Hands 1(b) specifically recognizes discarding a hand even when no bet is faced. Pagat's betting principles, Fold, corroborate it. The final candidate makes this explicit on a pending voluntary turn. Rechecking the odd-chip example leaves C out, 15 in the pot, and unchanged awards of 8 and 7. The main hand's B big-blind check decision and each fresh betting round likewise allow a fold. The final candidate also keeps the uncontested award explanation grounded in folds.
2. The incomplete-opening example left A's stack unstated. The reader gave the correct conditional minimum of 5 after C raised to 3. Supply A's stack of 50 to make the maximum and remaining chips determinate. With zero committed, A owes 3 and would have 47 left after calling, or may raise to 5–50 by adding that total. The first branch still has only a call of 1 or a fold because no full increment of 2 came back around. This adds a test premise without changing any ruling.

Two express play-foundation constraints are also repeated beside the relevant rules: identify eligible pots when a call exhausts the stack, and leave strategic judgment to the player. The source-change recheck applies to all three snapshots. These restatements change no observed result; the stage 5 answer already identifies both eligible pots, and the staged hand explanations contain no odds, grades or suggested actions.

These bounded changes were rechecked by the author against the controlling provisions and calculations. The independent reading is of the earlier exact draft, with the clarifications and their effects recorded above. It supplies positive evidence of an answer from the supplied prose and a valid counterexample if the prose leaves a premise missing. It establishes no general evaluator competence or coverage beyond these cases.

### Review findings and subsequent checks

Two reasoning-agent reviewers (both GPT-6.2 Sol, high effort) reviewed commit `1cd207fba381107543d57ab583172e28abf0ae72`. `review_standards` checked source attribution, digests, constitutional requirements and evidence limits. It found no hard violations and flagged one imprecise attribution. `review_spec` checked #3 and #4 against the candidate and confirmed the original, cumulative and short-case arithmetic, button and ranking rulings, privacy limits and scope. It found two partially satisfied requirements and no incorrect rulings or scope creep. Their findings are revision-bound review judgments for the owner. The repair addresses two specified missing cases and one attribution defect.

- Story 9 now explicitly distinguishes the raise by 20, raise to 50 at a target of 30, and addition of 40 from a prior contribution of 10. The repair author checked RRoP §14 rules 2–5 and these amounts. Existing raise ranges still use resulting round totals.
- The explanation of RRoP §5 rule 9 now specifies the declaration before discarding private cards when playing the board and explains the house's simultaneous reveal. The repair author checked the pinned provision and §3 Showdown 1–2 and 8. The board-only example still reveals both competing hands and divides 15 into 8 and 7.
- The original reader saw D fold, leaving the owner's help active only for A, who stayed in the hand. To address #4's missing after-fold comparison, the repair author derived [the alternative where A folds](worked-answers.md#if-a-folds-instead) from the stage 4 ledger and source rules. One 88-chip pot contested by B and C yields finals 178/88/68/198 or 178/0/156/198 with B's alternate cards. The author compared the projected help just before and after the fold, during the runout, after public disclosure and on historical revisits. Varying D's concealed cards changes no other seat's information. A and D are ineligible and their private cards remain concealed from other seats throughout settlement.

The repair author rechecked all three external source digests. The original staged questions and blind-reading observations retain their identities. The added branch and clarifications were checked by source reconciliation and explicit arithmetic and visibility projections. They were outside the earlier blind reading, and actual seat-view and recovery behavior remains to be demonstrated in the later implementation.

## Owner decision and limits

The source order, diagnostic interactions (rounds, turn rights, short and cumulative raises, private observations and disclosure, multi-pot settlement, odd chips, movement and account history), source identities and challenged examples are now documented. No unresolved material ruling arose in this scope. The expected seat-view comparisons are hand-derived, with causal variation in B's disclosure and invariance of other seats' inputs for the hidden D change. Future actual game execution still needs to demonstrate rule fidelity and the private observation boundary, including refusal and historical help after recovery. Physical dealing irregularities and other exclusions remain outside the selected promise. Continued use after source changes requires reconciliation of those affected rules and examples.

Rules accuracy for these examples has separate evidence from the owner's judgment of the worked explanation. On 2026-12-20, after discussing that acceptance question, the owner explicitly approved commit `c87ff1d677d1754ed0aac5be66614408d2a9c11e` and authorized PR creation, merge, pull and warranted issue closure. The approval is recorded as the owner's acceptance of the documentation. A reading duration or separate readability rating was not recorded. Later game implementation and its play evidence require their own activation and acceptance. The scope of this decision is the documented cash-game rules, worked hands and their verification. If a reader encounters a consequential unresolved source ruling, pause the affected work and return to the owner with evidence and the recommended resolution.

Constitution consulted at revision 2026-11-28.1 — AUTH-1–3, PURP-3 and 5–6, WORK-1–3 and 5, EVID-1–6 and 8, SEM-1–2, REP-1–3, AGENT-3–5, OPS-1–7 (including OPS-3 and OPS-5 in review repair), PUB-1, GOV-2, FID-1–4, SIM-2 and 4, EVAL-2 and INT-1–4. This documented rules prerequisite is an implementation specification for a later poker consumer. The actual consumer handoff and implementation evidence remain due.
