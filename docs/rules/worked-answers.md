# Worked answers (spoilers)

The full diagnostic inputs and independently derived answers are here. Try the staged hand first. The hand comes from [spec #3](https://github.com/joeloverbeck/poker-unfolded/issues/3) and [ticket #4](https://github.com/joeloverbeck/poker-unfolded/issues/4). The original hand and short cases were derived from the accepted choices, the RRoP provisions cited below and Pagat's high-hand rankings before submitting the candidate rules to the independent reader. The additional fold branch records a later author-derived check.

## Complete diagnostic deal

Seats clockwise A, B, C, D. Opening stacks 200, 32, 100, 200. D has the button, A the small blind and B the big blind. These are mid-evening stacks. A holds A♣ 9♦, B 6♥ 5♥, C A♦ 8♣ and D 7♣ 2♠. The board in order is A♥ J♠ 6♣ | K♦ | 6♠. Thirteen distinct cards. The three unused burn cards and remaining deck order are immaterial and deliberately unspecified. In one variant replace B's cards with Q♥ 5♥, in the other replace D's with Q♣ T♣. Preserve all public actions and the board. Each variant still contains thirteen distinct cards.

## Turn order and amounts

RRoP §4 opening and rules 1, 8–9 set the preflop order and blind credit. §14 rules 1–5 set opening and raise amounts. The house decision on committed actions governs rejection. In the table, *add* means fresh chips, *round* the actor's current-round total after acting, *left* that actor's stack afterward, and *pot* the aggregate committed so far before any return.

| Action | Add | Round | Left | Pot |
| --- | ---: | ---: | ---: | ---: |
| A posts small blind | 1 | 1 | 199 | 1 |
| B posts big blind | 2 | 2 | 30 | 3 |
| C calls | 2 | 2 | 98 | 5 |
| D calls | 2 | 2 | 198 | 7 |
| A calls | 1 | 2 | 198 | 8 |
| B checks | 0 | 2 | 30 | 8 |
| Flop, A bets | 20 | 20 | 178 | 28 |
| B all-in | 30 | 30 | 0 | 58 |
| C calls | 30 | 30 | 68 | 88 |
| D folds | 0 | 0 | 198 | 88 |
| A attempts raise to 50, rejected | 0 | 20 | 178 | 88 |
| A calls | 10 | 30 | 168 | 98 |
| Turn, A bets | 80 | 80 | 88 | 178 |
| C all-in call | 68 | 68 | 0 | 246 |
| A's unmatched 12 returned | −12 | 68 | 100 | 234 |
| River, no wagering | 0 | 0 | — | 234 |

- Before C calls preflop, C has 0 committed, owes 2, can fold, call for 2 (98 left), or raise to 4–100. D has 0 committed, owes 2, can fold, call for 2 (198 left), or raise to 4–200. A has 1 in, can fold, call for 1 more (total 2, 198 left) or raise to 4–200 (add 3–199). B has 2 in, 30 behind, may check, fold or raise to 4–32 (add 2–30). Posting does not consume B's option. Checks and calls finish preflop.
- On the flop A acts first and can check, fold or bet 2–198. After A bets 20, B has 30 and can fold, call 20 (10 left), or raise all-in to 30. A full raise would require 40. B's raise of just 10 is permitted solely because it exhausts the stack.
- C has 98 behind and has yet to act. C may fold, call 30 (68 left), or raise to 50–98 (add 50–98). B's increase did not reduce the full increment of 20. D likewise has 198 behind and can fold, call 30 or raise to 50–198. After D folds, A faces a total of 30 against the 20 A already put in. A may call 10 more, leaving 168, or fold. Since only 10 of the required 20 has come back around, A cannot raise, even though C can still respond. An all-in would also be an illegal raise. The attempted raise to 50, an edited amount, a request for help, ordinary speech, a pause, a disconnect, and rejected stale or duplicate requests leave A's turn, 178-stack and 88 committed intact; after a valid call, repeating it cannot subtract 10 again. Folded D and all-in B have no action. The flop closes when A calls.
- On the turn all round totals reset. A can check, fold or open for 2–168 while C can respond. The 80 bet leaves A 88. C has only 68 and may call all-in for 68 or fold, with no raise available. It costs C the entire stack to remain eligible for the main and side; only 12 of A's total goes unmatched. A's return produces stack 100, not an award. B and C have no chips left to wager. Nobody has an outstanding response, so finish the board and reveal A, B, C simultaneously. No meaningless check by A on the river.

## The hand as each member can see it

Each row names the best five by rank with ties between card choices permitted. Use a member's own two cards and the board only, as specified by RRoP §5 opening and Pagat's rankings. The table is an author-side reconstruction of separate private views, not a single seat's observation.

| Seat | Preflop | Flop | Turn | River |
| --- | --- | --- | --- | --- |
| A | Ace and nine, mixed suits | Pair A A J 9 6 | Pair A A K J 9 | Two pair A A 6 6 K |
| B | Six and five, hearts | Pair 6 6 A J 5 | Pair 6 6 A K J | Trips 6 6 6 A K |
| C | Ace and eight, mixed suits | Pair A A J 8 6 | Pair A A K J 8 | Two pair A A 6 6 K |
| D | Seven and two, mixed suits | High card A J 7 6 2 | High card A K J 7 6 | Pair 6 6 A K J |

A's five on the flop are A♣ A♥ J♠ 9♦ 6♣. The pair is the highest pair of the board ranks. An unseen ace with queen could beat it. A nine could make two pair. On the turn K♦ replaces 6♣; Q and T in a rival's hand could now make a straight. A nine could still make two pair. On the river both shared sixes join A's pair and K♦ is the kicker. The nine and jack drop out. Everyone can use the sixes, so the improvement may help rivals more. A six in a rival's hand gives at least three sixes. The river is final. No statement about C's actual eight or B's actual six is available until showdown.

B sees the five displaced by the king and then the arrival of a third six, C sees the eight displaced by the shared sixes and king, and D knows the folded cards remain ineligible no matter what the board becomes. Each may know the public turn and chip ledger. Only A has the owner's private help. After D folds, D may watch public play (including eventual reveals) without acting or giving private information to an active member. Before the simultaneous reveal, every other seat's hole cards remain concealed from D as well.

With B's alternate Q♥ 5♥, B has A Q J 6 5 high on the flop, A K Q J 6 high on the turn and pair 6 6 A K Q at the river. Only B's own private input changes until the reveal. With D's alternate Q♣ T♣, D has A Q J T 6 high on the flop and an ace-high straight A K Q J T from the turn on. Those cards belong to a folded hand and therefore affect no award or other seat's observations. A's stages, including a revisit of the flop after settlement, use the same own cards, then-visible board, actions and statuses in each deal. A boast from D about holding any card is public speech only. Varying D's hidden cards leaves the settlement and public history identical as well. These comparisons follow the authorized view boundary by construction and provide expected inputs/outputs for later actual seat-view checks.

## Settlement

RRoP §3 Showdown 1–2 and 7, Ties 1, 3–5; §5 opening; §14 context and the house's simultaneous reveal. Pagat's side-pot example independently uses the same contribution-cap principle. After returning the unmatched 12, cumulative contributions from A, B, C, D are 100, 32, 100, 2. D's 2 remain in play, with no eligibility.

| Pool | Contributions | Eligible | Award |
| --- | --- | --- | --- |
| Side, 136 | A 68 + C 68 | A, C | 68 each |
| Main, 98 | A 32 + B 32 + C 32 + D 2 | A, B, C | B 98 |

The side-pot tie is exact: A♣ A♥ 6♣ 6♠ K♦ versus A♦ A♥ 6♣ 6♠ K♦. Both have aces, sixes and the king. On the turn the private nine and eight were the first difference after the aces, king and jack. The river removes that difference. B's 6♥ 6♣ 6♠ A♥ K♦ wins the main; trips rank above two pair. There is no comparison using suits. In the alternate B deal, B's single pair loses to both A and C, so they split 98 for 49 each in addition to the side-pot awards. Folded D's hand is never revealed.

| Seat | Start | Committed after return | Awards | Final | Alternate B final |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 200 | 100 | 68 | 168 | 217 |
| B | 32 | 32 | 98 | 98 | 0 |
| C | 100 | 100 | 68 | 68 | 117 |
| D | 200 | 2 | 0 | 198 | 198 |
| Total | 532 | 234 | 234 | 532 | 532 |

## If A folds instead

This additional author-derived projection starts from stage 4, with C having called and D having folded. Keep the same deal and public events to this point. Let A fold while facing the extra 10. A adds zero chips, retains 178, and gives up all pot eligibility. The 20 from A's flop bet stays committed. Since B is all-in and C has already matched B's wager, no further betting decision is needed. Deal K♦ and then 6♠ and reveal B and C together. By RRoP §3 Showdown 7, §14 table stakes and the house runout and settlement rules, the whole pot belongs to the B/C contest.

| Seat | Committed in hand | Stack after fold | Award | Final | Alternate B final |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 22 | 178 | 0 | 178 | 178 |
| B | 32 | 0 | 88 | 88 | 0 |
| C | 32 | 68 | 0 | 68 | 156 |
| D | 2 | 198 | 0 | 198 | 198 |
| Total | 88 | 444 | 88 | 532 | 532 |

Contribution layers are 8 (2 each), 60 (20 each from A, B and C), and 20 (10 each from B and C). All three have B and C as their eligible members, forming one pot of 88. There is no unmatched excess. B wins with three sixes against C's two pair. With B's alternate Q♥ 5♥, C wins all 88 with two pair against one pair. Replacing D's cards with Q♣ T♣ leaves the pot, awards and closing stacks unchanged.

Compare A's private help in this fold branch for the original deal, the alternate B deal and the alternate D deal. A's A♣ 9♦, the public actions (including D's boast), board, round commitments and stacks are identical within each of the following moments across all three deals. B, C and D's cards are concealed throughout these moments.

| Moment | A's expected private help in all three deals |
| --- | --- |
| Before folding on the flop | Pair A A J 9 6, 20 committed this round, pot 88, call for 10 leaving 168 or fold keeping 178, no raising right. D's boast establishes no card. |
| Immediately after folding | Same board and best five. Pot 88 and stacks 178/0/68/198. A has folded, has no wagering choices or eligibility, and can watch. |
| Turn before disclosure | Pair A A K J 9, six displaced. A rival with Q and T could make a straight, but no holding has been established. A remains folded. |
| River before disclosure | Two pair A A 6 6 K, with nine and jack displaced. Everyone can use the sixes, the board is complete and the award is still unknown. A remains folded. |

After disclosure A's current help can explain B's win in the original deal or C's win in the alternate B deal, using the newly public private cards and awards. A's two pair cannot win because A folded. The alternate D cards never become public, so A's current explanation is identical to that of the original deal. Revisiting the flop decision, the moment just after folding or the river before reveal uses the facts and statuses from that moment, yielding the same corresponding explanation across all three deals even after settlement. Only A sees A's private cards and help. Only D sees D's private cards; A's and D's cards stay concealed from all other seats through disclosure and subsequent reviews. These are expected projections under the rules and play and people foundations, derived after the independent reading.

## Short cases

Each case is independent of the four-member hand. The sources are the same.

- **Cumulative increases (§14 rules 3–4).** On a fresh round A and C each have 100, B has 30 and D has 40. A opens 20, B raises all-in to 30, C calls 30, D goes all-in to 40. A faces 20 more since acting, a full original increment. A may fold, call 20 (40 committed, 60 left) or raise to 60–100 (add 40–80). If A calls, C owes 10, can call for 10 (40 total, 60 left) or fold, and may not raise. After both call, new chips total 150. B has contributed 30, while A, C and D each contribute 40: 120 in the first layer, 30 in the next. If D instead has 39 and goes all-in, A owes 19 and has no raise; C owes 9 after A calls. The new chips total 147 (120 + 27). Include prior rounds separately in a whole-hand settlement.
- **Incomplete opening (§14 rules 2–5).** On a postflop round A, C and D each have 50. A checks, B has only 1 and opens all-in for 1. C may call 1 (49 left), fold or raise to 3–50. A call followed by D's call leaves A facing 1; under the full-size reopening rule A may call 1 or fold, with no raise. If C raises to 3 and D calls, A may fold, call for 3 (47 left) or raise to 5–50 because a full increase came back around. A cannot complete the short opener to 2 as a non-all-in raise. Here there is no need to increase a short opening call to the usual minimum.
- **Short big blind (§4 rules 1 and 9; §14 rule 2).** With button D, A has 20, B has 1, C and D have 20. A posts 1 and B posts the available 1. C's call is still 2 and its legal full raise is to 4–20. Let C and D call 2 and A add 1. B has no turn and remains all-in. Total 7: one chip each into the first 4, one additional chip apiece from A, C, D into a pool of 3 that they alone may win. The remaining stacks are 18, 0, 18, 18 (54 + 7 = 61).
- **Ace-low versus six-high (Pagat, straight).** Board A♠ 2♦ 3♥ 4♣ K♦; A has 5♦ 9♥, B 5♣ 6♥. A makes 5 4 3 2 A, B makes 6 5 4 3 2. B wins despite A's ace. With 2 each committed and no further bets, B receives all 4. With starting stacks 20 each, A ends at 18, B 22.
- **Board alone and odd split (§3 Ties 1 and 3–5; §5 opening and house reveal).** Three members A, B, C clockwise, C button, starting 20 each. A posts 1 and B 2; C raises to 5, both call. Flop A♠ K♠ Q♠, A checks, B checks, C folds. A and B check through J♠ and T♠. Board is a royal flush; A has 2♥ 3♦, B 4♥ 5♣, C folded with 6♦ 7♥. All could make the same board hand, but only A and B compete. Each receives 7 from the pot of 15, with the remaining 1 going to A clockwise after C. Final stacks 23, 22, 15, total 60. Both reveal at showdown even though the board alone supplies the winning cards.
- **Fold win (§3 Showdown, house visibility).** Heads-up A button posts 1 from 20 and B posts 2 from 20. A folds. B's unmatched chip comes back; matched contributions make 2 awarded to B. B does not show and no card comparison occurs. Closing stacks 19 and 21, total 40. No flop is dealt.
- **Button movement (§4 rules 2–3; §16 discussion 1).** A, B, C, D clockwise, D button, A small blind, B big blind. If B leaves, C is due the big blind, B's former seat is the missing small blind and A holds the button. If A leaves instead, C is due the big blind, B posts the small blind and A's former seat holds the dead button. If C and D leave, B had the most recent big blind and takes the button and small blind, A the big blind. With funded stacks of 20 each, after posting B has 19, A 18, pot 3. B acts first preflop and the other way round after the flop. If A and D remained after the first hand, neither had yet posted the big blind: D takes the big blind as next clockwise from B, A takes button/small blind. The following heads-up hand swaps the blinds.
- **Top-up, rebuy and departure (house, RRoP §2 Procedures 8; §3 Buy-in; §14 rule 14).** Member first buys 200, falls to 37 and pays 163 to top up to 200. Total buy-ins 363. Loses all 200, elects to rebuy for 200, total 563, and later leaves at 240. Net −323. The 240 stack comes back, the member's prior evenings stay recorded, and additions total 563. A member can leave at zero without another buy-in. These individual account amounts are costs and returns, while chips passing between members during a hand must be conserved.
