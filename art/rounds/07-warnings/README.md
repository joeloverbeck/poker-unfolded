# Round 7: what could beat you, at a glance

This round is the [visual direction study](../../README.md) for two things in Help that the owner could not read quickly. The rows in the middle did not say which of them were dangerous, and a panel such as "At least a pair" did not say what its cards meant. The layout, the panels and the climb stay those of [round 3](../03-help/README.md), and the painted look stays that of [round 5](../05-overhaul/README.md).

**Selection.** The owner chose A, the red rows with marks, and 4a, the linked card backs, on 30 December 2026. [What the selection settles](#what-the-selection-settles) lists what carries into dependent work.

The owner also decided, on 30 December 2026, that only the chosen pictures go into the repository. [What was declined](#what-was-declined) says in words what the others were.

| The selection | |
|---|---|
| All three sorts of row, on the river | [selected-river.jpg](selected-river.jpg) |
| Any pair beats you | [moment-any-pair.jpg](moment-any-pair.jpg) |
| Only higher pairs beat you | [moment-higher-pair.jpg](moment-higher-pair.jpg) |
| With a card still to come | [moment-next-card.jpg](moment-next-card.jpg) |

These boards are 3072 × 1728. A changed copy of the game drew them, so the facts are the game's own. The hands are invented, and so are the name and the lines around Help.

## What the selection settles

**The rows.** Every row of the order of hands is one of these:

| Row | It means | Its looks |
|---|---|---|
| Dangerous | Some rival could have it and beat you, with the cards on the table now | A red plate, and a red disc with "!" on its left edge |
| Safe | Some rival could have it, and you would win | The blue plate of round 5, and a green disc with a tick |
| Impossible | No rival can have it with the cards on the table now | No plate, only faint lettering |
| Yours | Your hand now | The blue plate with the gold line. It has the "!" too when a better hand of its own kind could beat you |

- A row that the next card could bring keeps its plate, even if nobody can have it yet. It has no disc then.
- The key above the rows says "could beat you" and "you’d win" beside the two discs. It replaces "strongest first".
- The rows look the same after you fold and when you look back at a hand, wherever Help says what could beat you.
- The rows are marked for every kind of hand that could beat you, also for those that no panel shows.

**Red is new.** Round 5 keeps coral for what you press. This red is darker, and it is only for rows that could beat you, which nobody presses.

**Two ways to one hand.** A panel can name two ways to the same hand: one card that is enough, or two cards alike. They stand side by side with "or" between them, each under its own words.

- "One of these" stands over the single cards.
- **Any pair.** When every pair beats you, the other side shows two card backs joined by an equals sign, under "any pair".
- **From a rank up.** Otherwise it shows the lowest pair that beats you, joined by the same sign, under words such as "a pair, 10s or higher". The rank in those words comes from the game.
- **One pair only.** Where a single pair counts, such as two aces, the words are "this pair".
- A full house still lists its pairs, because a higher pair may not make one.
- The panels for the next card follow the same rules. No board here shows one.
- Below the name, the panel says why both ways count: "one would match a card on the board, a pair needs no match", or "either would make a pair beside the one on the board".

**No more stacked tiles.** Where more than three pairs count, each pair is one tile under "a pair of these". Up to three stay cards.

## What was declined

- **Plum rows,** plain or with the same discs: too close to the blue ones to be seen as a warning.
- **Red rows with words** such as "beats you" on each: on the turn the words run into the names beside the climb.
- **For a pair:** two lines of tiles, two gold squares on cards, the words "any" and "pair" or a question mark on the cards, "2 2 to A A", "A A down to 2 2", and only words. Lettering on a card looks as if it were printed there, and a range takes longer to read.

## Places

All in the 3072 × 1728 of the boards. The rows lie where they did.

| | Place |
|---|---|
| [The red plate](elements/row-red.png) | over the whole row, drawn at 0.4. It is the plum button of round 5 in another colour, cut at the same corners |
| A disc on a row | radius 25, its middle 2 inside the left edge, above the panels’ pointers |
| A disc in the key | radius 17, its middle at 363 from the top |
| The pattern of cards in a row | from 1212, which was 1204 |
| The name and the line below it | from 1410, which was 1404 |
| "Your hand now" | from 1212, which was 1192 |
| Two linked cards | 98 × 140 each, 26 apart |
| The equals sign between them | on a cream disc of radius 25, in the middle of two backs and level with the ranks of two faces |

The discs are `#e84a3a` and `#2f8f5b`. An impossible row has a veil of `#1b2038` over its lettering, at 69%.

## Colours

These are the distances in a simulation of deuteranomaly, at a severity of 0.6 and of 1.0:

| | 0.6 | 1.0 |
|---|---|---|
| Red row and blue row | 49 | 51 |
| Red row and no plate | 53 | 55 |
| Red row and a rival’s panel | 50 | 52 |
| Red row and a coral button | 23 | 23 |
| The two discs | 37 | 33 |
| Blue row and no plate | 13 | 13 |

A blue row and an impossible one are near each other in colour alone, so the frame, the strength of the lettering and the disc tell them apart.
