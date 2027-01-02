# Choosing a visual direction

The target is a fixed, illustrated desktop table with expressive anime portraits. Keep the human hand, shared cards, stakes, speaker, bets, stacks, pot, turn and decisions readable from the normal playing position. Use depth or motion only where it helps the owner follow events. The owner should never have to orbit a camera to read a bet. The accepted direction for the table is alternative G of [round 1](rounds/01-table/README.md), which the owner selected on 21 December 2026. The accepted direction for arriving and for the time between hands is alternative M of [round 2](rounds/02-evening/README.md), selected on 25 December 2026. The accepted direction for the Help sheet is alternative T of [round 3](rounds/03-help/README.md), selected on 28 December 2026. The accepted direction for a changing lineup, the size of the portraits at the table and the page of a seat in the hall, is alternatives W and AA of [round 4](rounds/04-lineup/README.md), selected on 29 December 2026. On 30 December 2026 the owner selected a new look for all of it in [round 5](rounds/05-overhaul/README.md): the painted room and portraits, the table's perspective and the places on it, the cards, chips and lettering, the painted boards of every screen, and speaking together with an action. Where round 5 differs from an earlier round it replaces it. What it does not mention stays as those rounds settled it. On the same day the owner selected the wall of members for choosing who comes, in [round 6](rounds/06-wall/README.md). It replaces the page of a seat and the sheet on the landing. Also on 30 December 2026 the owner selected red rows with marks for what could beat you in Help, and linked cards for a pair, in [round 7](rounds/07-warnings/README.md). On 31 December 2026 the owner selected the pot at the table, the end of a hand, Help after it and movement for the whole game in [round 8](rounds/08-pot-and-movement/README.md). It says what moves, how long it takes and what stays still. On 1 January 2027 the owner selected how the deck lifts for the cards that go under it, in [round 9](rounds/09-under-the-deck/README.md). On the same day the owner selected how Help draws the two cards that a rival could hold, in [round 10](rounds/10-holdings/README.md). On 2 January 2027 the owner selected how the volume is changed at the table and in the hall, and how that moves, in [round 11](rounds/11-volume/README.md).

## Before any dependent spec or ticket

Check the accepted design on main. If it covers the work, cite it and identify what carries over. If a new visual direction needs a decision, follow this sequence before drafting a dependent spec, ticket or implementation plan. Work is dependent when a screen will show its result, even where the work itself draws nothing: the selected look decides which facts it must supply. Run the study in the working session, ahead of the spec. This applies to later changes of direction too.

1. Choose the same representative play moment for **at least three competent, materially different alternatives**. Give each a credible composition, type, color, hierarchy and finish at playing size. Recoloring one layout gives the owner only one option. For a table study, try a crowded decision with an amount to call, a changing best five and an unacknowledged line.
2. Commission the pictures of **each** alternative from Gemini, with [requests](#ordering-pictures) that you write (the owner's decision, 29 December 2026). Give each alternative its own request, and open the prompt with what sets it apart. Attach the same pictures to all of them: the members' portraits or the [style plates](../GLOSSARY.md#the-look) that apply and, for anything seen in perspective, a plain grey layout. The layout guides Gemini and stays out of the game. Clean, cut out and trace what comes back in VectorCraft. Then compose the playable context in FigCraft, with the real portraits and words. When timing or animation affects the choice, include comparable motion studies using EffectCraft for effects and compositing and/or AniCraft for complex animation.
3. Keep editable sources and comparable previews. Check the actual exports. Present the alternatives together, explain the tradeoffs for play, and recommend one. Give the owner filenames, rendered dimensions, absolute paths and shell-quoted `xdg-open` commands privately. The owner can pick, ask for revisions or decline all of them. With the pick, ask whether the declined studies stay in the repository. `PUB-1` needs that decision before they reach main.
4. Record the owner's selection and the decision on the declined studies with the studies. Submit the design and decision in a dedicated PR, merge it under the repository's authority, pull main locally and verify the selected files there. Only then draft the affected spec or tickets, linking the merged direction. A chat selection or open PR leaves this step unfinished.

## Colours

Colours that carry a meaning, or that divide one large area from the next, have to stay apart for red-green colour-blind eyes too. Compare them in a simulation of deuteranomaly before the owner sees an alternative. Show each meaning in a shape, a place or a word as well.

## Portraits and sources

For generated pictures, prepare briefs and [order from them](#ordering-pictures). The owner requests the images in Gemini's Nano Banana 3 web app and chooses among them. For portraits, plan consistent identity, framing, costume, eyeline and lighting across expressions. For the first pictures of a new member, attach several members' base portraits and never one alone, so that nobody copies one other member (the owner's decision, 30 December 2026). In the painted look of round 5, portraits are raster paintings stored as WebP without VectorCraft tracing (see [the portraits' notes](portraits/README.md)); for earlier flat-colour studies, trace and refine the chosen PNGs in VectorCraft and check recognition and expression changes in FigCraft at actual seat size. A cast idea, source image or mockup alone grants no permission to publish it. Keep private inputs out of Git and use only material cleared for the public PR. Check in the editors that committed projects reopen without missing links. `scripts/check` refuses a personal path or a file link in any file under `art/`.

## Ordering pictures

Every image that has to be commissioned goes through `scripts/next-picture`, whatever it shows: a portrait, a background, a card, a chip or anything else (the owner's decision, 29 December 2026). The agent writes one request for each chat, and the owner's part is to run the command, attach, send and download.

A request is a folder in `~/.local/share/poker-unfolded-pictures`, outside the repository, where the pictures stay too:

- `prompt.txt` holds what the owner pastes, taken from the brief.
- `images/` holds the pictures to attach, `01-…`, `02-…`. With nothing to attach it is there and empty.
- `names.txt` is for a chat that gives several pictures: a file name for each, one to a line, in the order of the prompt. Without it the one picture gets the folder's name.

The requests are ready once `scripts/next-picture list` shows each of them as waiting. Then give the owner the command:

```sh
scripts/next-picture           # the first request that lacks a picture
scripts/next-picture caldra-C  # one request, by its name or a part of it
```

The program is the family's `unfolded-drawing-requests`, whose documentation says the rest. `next-picture/` gives it this game's name and folder.

## Project MCPs

Launch a fresh development session from the checkout root with the four CLI binaries on PATH. Trust this project where appropriate and approve its servers if prompted. Claude Code uses [the project JSON](../.mcp.json), also linked under `.agents`. Codex uses [the project TOML](../.codex/config.toml). These headless stdio servers read and write inside `art/`. Keep them out of player sessions.

| Registration | Executable | Version checked at founding |
| --- | --- | --- |
| vectorcraft-poker | vectorcraft-cli | 0.25.3 |
| figcraft-poker | figcraft-cli | 0.20.0 |
| effectcraft-poker | effectcraft-cli | 0.26.0 |
| anicraft-poker | anicraft-cli | 0.3.0 |

If a required editor is missing, restore the CLI on PATH, restart the development session and check its tool list before proceeding with the study. A server handshake establishes availability only.

The editors' command lists leave out three things:

- Pass `"stroke": "none"` on every fill-only path in VectorCraft. Without it the path takes the stroke last used.
- A resumed session starts with no open document and no loaded typeface. Save before pausing, then reopen each file and load the [study typefaces](fonts/README.md) again.
- Inspect layout in a reduced preview (`maxSize` in FigCraft, `max_side` in VectorCraft) and detail in a crop of the layers in question. Read a full-size still only to verify a final export.

The owner judges the rendered alternatives. This procedure applies `AUTH-2`, `EVID-3`, `EVID-7`, `EVID-8` and `PUB-1`.
