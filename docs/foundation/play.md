# Reading a hand at The Side Pot

Choose no-limit Texas Hold’em. Everyone reacts to the same shared cards. A change in bet size can say something about the person making it. Use a standard 52-card deck without wild cards, a rotating dealer button, small and big blinds, and table stakes. Keep the blind amounts steady through the evening. Only chips in play at the start of the hand can be wagered. The game deals, enforces turn order and legal amounts, resolves each pot and accounts for every chip. No house cut.

## While deciding

Keep the cards, whose turn it is, the last action, chips already committed this round, remaining stacks, pot amounts, price to continue and available actions readable together. Distinguish the amount to add from the total bet. Show the outcome of an amount selection before commitment. A legal minimum, maximum and easy sizing controls should spare arithmetic while leaving the size up to the player. Reading an explanation, advancing dialogue or editing an amount cannot place a bet.

For example, “Mara raised to 30. You have 10 in already” stands beside a button that says “Call 20”, with 30 in and 70 left. Derive every clause from the current state. If calling costs the last of your chips, explain which pot you can win. If raising is closed, say why. These facts belong beside the buttons. Help does not repeat them or explain what checking, folding and raising do.

Before the flop, describe the two private cards honestly. “Both are hearts” makes sense. A five-card flush does not exist yet. From the flop onward, mark the best five, name the hand and show exactly which cards play. Include when a private card drops out or the board alone plays. Equal choices of five must never imply that suit breaks a tie. Give the player a nearby way to see the full order of hands with the current one marked. It is there until the hand ends. After that, help compares the hands that were shown instead, because the owner found on 31 December 2026 that the whole order no longer helps then.

Explain the hand **on this board**. Show what changed with the latest card and a short, concrete way a future card could help or hurt while cards remain. Separate a made hand from a possible draw and a possible opposing holding from a fact. Keep the essentials visible and further detail available at the player's pace. After the last card, stop speculating about future draws.

## One nine, three different jobs

You have **A♣ 9♦**. Here is how the help should read in one illustrative deal.

| Shared cards as they arrive | What you can tell |
| --- | --- |
| A♥ J♠ 6♣ | Pair of aces, the highest pair on this board. Your other cards are jack, nine and six. An opponent with an ace and a queen would beat you. Another nine would give you two pair. |
| K♦ arrives | Still a pair of aces. King, jack and nine now count beside them. The six dropped out. Someone holding queen and ten could already have a straight. |
| 6♠ arrives | Two pair, aces and sixes. The king is the fifth card. Your nine and the shared jack both sit out. Your hand improved, but everyone can use those sixes. |

If a player shows **A♦ 8♣**, put the two best fives alongside one another. On the turn your nine would have beaten their eight after matching the king and jack. On the river both play **A A 6 6 K**. You split this pot if you are the only two eligible players. Explain that the king is the *kicker*, the side card that could break a tie, and here it is shared. If someone instead shows **6♥ 5♥**, point to their three sixes and explain why they beat two pair. An unshown hand stays unshown.

At showdown compare the relevant hands in order until the first difference, or explain why all five tie. Explain eligibility and payouts per pot, including splits. When everyone else folds, explain why the last player takes the pot without claiming they had better cards.

## Where the help stops

Compute help from the human's own cards, public history and revealed information at that moment. Two deals with identical visible facts must offer the same help even if every concealed card changes. That includes after folding and when revisiting an earlier decision. No peeking at a folded hand, opponent notes, deck order or future board. An opponent’s boast never becomes a revealed card.

Start without odds, percentages, win meters, grades, recommended moves or suggested strategic bet sizes. The owner wants to decide what the bets mean. Revisit this boundary only after the owner has tried it. Showdown explanations and rules help stay available regardless of skill.

## Evidence needed before claiming fidelity

The [Hold’em overview](https://www.pokerstars.com/poker/games/texas-holdem/) explains the variant choice. Before implementation, establish the exact governing cash-game rules, their precedence and the club's house decisions with the owner. Resolve buy-in bounds, short stacks, minimum raises, reopening action, showing or mucking, odd chips, heads-up blinds and leaving the table. Don't assume tournament conventions. Unsupported rulings stay open.

Derive hard examples independently of implementation. Include an ace-low straight, a board everyone plays, a counterfeit pair or displaced kicker, and a short all-in with unequal stacks where raising rights and pot eligibility differ. Trace one interacting case through legal controls, private observations, public explanation and settlement. Check chip conservation including uncalled excess. Check the owner can follow the change without pausing to do hand arithmetic. Correct payouts and useful explanations need separate evidence.

For a worked hand with the answers withheld, follow the [independent reading procedure](../agents/domain.md#checking-a-worked-hand).

Applies `FID-1` through `FID-4`, `REP-1`, `REP-2`, `SEM-1`, `EVID-3` and `EVID-4`.
