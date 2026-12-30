# Round 4: more members than seats

This round is the [visual direction study](../../README.md) that comes before the spec for a changing lineup. Two members join, Petronella and Caldra, so for the first time more people belong to the club than can sit down. The round asks two things: how large the three portraits should stand at the table, and how the owner changes who comes tonight. Everything else keeps the look that [round 1](../01-table/README.md) and [round 2](../02-evening/README.md) settled.

**Selection: W for the sizes and AA for the hall.** The owner selected both on 29 December 2026, W at the first look and AA at the second. [What the selection settles](#what-the-selection-settles) lists what carries into dependent work.

The owner also decided, on 29 December 2026, that every study of this round stays in the repository, the declined boards of U, V, X, Y, Z, AB and AC and their sources included. `PUB-1` asks for that decision before declined work reaches main. The declined boards are a record of the comparison. Nothing may be built from them.

| The selection with the two new members | |
|---|---|
| **W** at the table | [selected-table.png](selected-table.png) |
| **AA** in the hall | [selected-hall.png](selected-hall.png) |

| Sizes at the table | Left and right | Across | |
|---|---|---|---|
| As built before this round | 1040 × 1248 | 720 × 864 | [today.png](today.png) |
| **U. One size** | 850 × 1020 | 850 × 1020 | [u-one-size.png](u-one-size.png) |
| **V. A little depth** | 920 × 1104 | 790 × 948 | [v-a-little-depth.png](v-a-little-depth.png) |
| **W. Smaller sides** (selected) | 850 × 1020 | 720 × 864 | [w-smaller-sides.png](w-smaller-sides.png) |

| The hall, second look | |
|---|---|
| **AA. The seat's page** (selected) | [Reading about somebody](aa-1-reading.png), [after asking them](aa-2-after-asking.png) |
| **AB. Rows that run on** | [ab-rows-that-run-on.png](ab-rows-that-run-on.png) |
| **AC. The table plan** | [ac-the-table-plan.png](ac-the-table-plan.png) |

| The hall, first look | |
|---|---|
| **X. On the member's page** | [x-on-the-members-page.png](x-on-the-members-page.png) |
| **Y. In the list** | [y-in-the-list.png](y-in-the-list.png) |
| **Z. A page for the table** | [z-a-page-for-the-table.png](z-a-page-for-the-table.png) |

Every still is 3072 × 1728. On the boards of the first and second look the purple figures stand in for Petronella and Caldra, whose portraits did not exist yet. The blank faces marked "a later one" test a seat that five people share. Nobody is planned for them. Petronella's introduction on the boards is a draft.

## What was settled before the study

The owner accepted these on 28 and 29 December 2026. They hold for every alternative.

- Each member keeps one seat for good, the one that their portraits are drawn for. Petronella shares the left seat with Lucian, and Caldra the right one with Casimir. Hedvig sits across alone for now.
- The club draws one member for each seat, and never the lineup of the last evening again.
- In the hall, before sitting down, the owner can ask another member of a seat instead.
- A seat that somebody leaves stays empty for the rest of the evening.

## The sizes: U, V and W

The heads fill their pictures alike, so the difference at the table came from the seats and not from the drawings. Lucian's head was about 560 pixels tall on the screen and Hedvig's about 400. No finished portrait has to be drawn again.

- **U** gives everybody one size. Hedvig faces the owner with a crown of plaits, and at that size she looms over the others.
- **V** keeps a little of the old depth. She still looms slightly.
- **W** only makes the sides smaller. It looks the most even, leaves Hedvig as she is, and leaves room above the right seat for a pair of horns.

## The hall: X, Y and Z, then AA, AB and AC

- **X** puts "Also sits here" at the foot of a member's page. The owner asked what it would look like with several others in the same seat.
- **Y** puts a small face with "swap" in each row of the list. The owner declined it: it looks crowded, and breaks as soon as a third member shares a seat.
- **Z** shows everybody on one page, seat by seat. The owner liked how much company it shows, and missed the introductions and the tie to the list at the left.

The owner asked for stronger merges, so the second look puts five people in the left seat.

- **AA** comes from X. The page of a seat begins with everybody who sits there, and the open one's page follows below. The owner chose it: it shows the people for the seat they opened, and the introduction stays large and clear.
- **AB** lets each row of the list run on into the others of that seat, with a small page below them.
- **AC** comes from Z. Three columns stand as the seats do, with a narrow page beside them.

AB and AC show the whole club at once. The owner saw that as a drawback in the end, because somebody who changes the lineup usually has one seat in mind.

## What the selection settles

**At the table, on a screen of 3072 × 1728**

| Seat | Left edge | Top edge | Size |
|---|---|---|---|
| Left | −70 | 140 | 850 × 1020 |
| Across | 1176 | 30 | 720 × 864, as before |
| Right | 2292 | 140 | 850 × 1020 |

**In the hall**

- The list at the left stays as round 2 drew it. It shows who comes tonight and how far each of them is.
- The page of a seat begins with its place at the table and a row of faces, one for each member who sits there, with the name below. A white frame marks the one whose page is open. "tonight" in gold marks the one who comes. The faces keep their order whoever comes.
- Pressing a face opens that member's page below the row: portrait, name, seat, who plays them, and the introduction. Nothing else changes yet.
- For a member who is not coming tonight, a white button at the foot says "Ask Petronella tonight", and beside it "Lucian comes another evening".
- Pressing it moves "tonight" to the new face and puts the new member into the list, on the way. Their page stays open and the button goes. The one they replaced can be asked back in the same way.
- What leaves this computer, and the name that the first hand waits for, follow the lineup.
- Six faces fit in the row. A longer row scrolls, and so does an introduction that does not fit, each with a scroll bar in sight.
- A seat with one member shows that one face.

## The two new faces

The owner chose the [face at ease](../../portraits/README.md) of [Petronella](../../portraits/petronella/petronella-at-ease.webp) and of [Caldra](../../portraits/caldra/caldra-at-ease.webp) on 29 December 2026 (repainted in [round 5](../05-overhaul/README.md) and stored as WebP from issue #180). In the selected boards Caldra's horns stand clear of Pause, Leave and her balloon. The small squares of the hall cut the horns at the top and Petronella's hair at the left, and both can still be told at once.

## What the study rests on

- **Bottleneck.** The spec for the lineup cannot describe the table or the hall until the sizes and the way to ask somebody are chosen.
- **Decision it waited on.** The owner picks, asks for revisions or declines all.
- **Work it displaces.** Drafting that spec, which waits for the merged selection.
- **Burden and ceiling.** The unit is one look. The three looks of the earlier rounds were taken as the limit. The sizes used one and the hall two.
- **Stop and return.** The round ended when the owner selected AA.
- **What it does not show.** The boards are still pictures. They say nothing about how the lineup is drawn, how a new member arrives, or whether the two are good company.

Rules consulted at revision 2026-11-28.1: `ADOPT-1`, `ADOPT-2`, `AGENT-5`, `AUTH-1`, `AUTH-2`, `AUTH-3`, `EVID-3`, `EVID-4`, `EVID-5`, `EVID-6`, `GOV-1`, `OPS-1`, `OPS-4`, `OPS-6`, `OPS-7`, `PUB-1`, `PURP-1`, `PURP-2`, `PURP-3`, `PURP-4`, `REP-2`, `WORK-1`, `WORK-2`, `WORK-3`, `WORK-5`.

## Sources and exports

The editors were vectorcraft-cli 0.25.3 and figcraft-cli 0.21.0, driven through their project MCP servers.

| File | Made in | What it is |
|---|---|---|
| [sizes.figcraft](sizes.figcraft) | FigCraft | The five boards of the table. It began as a copy of round 1's `table.figcraft` |
| [hall.figcraft](hall.figcraft) | FigCraft | The accepted hall and the eight boards made from it. It began as a copy of round 2's `evening.figcraft` |
| `*.png` | FigCraft | Each board exported at scale 1, 3072 × 1728 |
| [elements/](elements/) | VectorCraft | The three stand-in figures, `stand-in-petronella`, `stand-in-caldra` and `stand-in-later`, each with its PNG |

To redraw the text, load Nunito from [art/fonts](../../fonts/README.md) with `text.loadFont` after opening a file.
