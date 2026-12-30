# Portraits of the members

All five members have 17 painted faces each, chosen on 30 December 2026 in [round 5](../rounds/05-overhaul/README.md) ([overview](../rounds/05-overhaul/selected-portraits.jpg)). They follow the [portrait procedure](../README.md#portraits-and-sources) and replaced the earlier flat-colour VectorCraft tracings of [issue #96](https://github.com/joeloverbeck/poker-unfolded/issues/96) (Lucian, Hedvig and Casimir) and [issue #152](https://github.com/joeloverbeck/poker-unfolded/issues/152) (Petronella and Caldra).

| Member | Seat | Turned | Original brief | State |
| --- | --- | --- | --- | --- |
| **Hedvig** | across | facing you | [Brief](hedvig/brief.md) | All 17 repainted in round 5. Her examining face is wider at the left so her raised arm stays whole. |
| **Lucian** | at your left | toward the table, to the right of the picture | [Brief](lucian/brief.md) | All 17 repainted in round 5. |
| **Casimir** | at your right | toward the table, to the left of the picture | [Brief](casimir/brief.md) | All 17 repainted in round 5. |
| **Petronella** | at your left | toward the table, to the right of the picture | [Brief](petronella/brief.md) | All 17 repainted in round 5. Her worried face is wider at the right so her arm stays whole. |
| **Caldra** | at your right | toward the table, to the left of the picture | [Brief](caldra/brief.md) | All 17 repainted in round 5. |

## The faces

A member chooses among 15 for their own lines: at ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered, bored and sincere, and two that only they have.

| Member | Their own two |
| --- | --- |
| Lucian | mortally wounded, struck by inspiration |
| Hedvig | an examining look, a flat stare |
| Casimir | a salesman's regret, a little bow |
| Petronella | taking aim, far away |
| Caldra | coveting, outbid |

The window sets the last two: thinking and dozed off. No face says anything about cards.

## The frame

A standard painted portrait is 1200 × 1502 pixels (4:5) with a clear background: the same figure and scale as the earlier 1200 × 1440 (5:6) portraits, with 62 pixels of transparent headroom added at the top.

Two portraits are wider because an arm reached past the edge. Both keep the 1502-pixel height and scale of the member's other faces:

- **Petronella's `worried`**: 1349 × 1502, keeping its left edge and reaching 149 source pixels further right.
- **Hedvig's `examining`**: 1502 × 1502, keeping its right edge and beginning 302 source pixels further left (181 pixels at her 720-wide seat).

| Where it shows | Standard drawn size on 3072 × 1728 | How much of it shows |
| --- | --- | --- |
| Hedvig's seat | 720 × 901 | Head and shoulders above the table rail. A wider portrait keeps this height and scale and reaches further to its declared side. |
| The seats at the sides | 850 × 1064 | Head and shoulders above the table rail, shifted up by the 62-pixel headroom so the figure stays where it was. |
| A member's page in the hall | 453 × 567 behind an opening of 330 × 314 | Head and shoulders, cut from the same place as before. |
| A face in the seat's row in the hall | 225 × 282 behind an opening of 144 × 144 | The head, cut from the same place as before. |
| A row in the hall | 234 × 293 behind an opening of 150 × 150 | The head, cut from the same place as before. |
| A row on the sheet between hands | 160 × 200 behind an opening of 116 × 116 | The head, cut from the same place as before, also for wide portraits. |

So a face has to work by the head alone. A raised hand helps only close to the chin.

## How the painted set was made and what replaced what

- **What replaced what.** In [issue #180](https://github.com/joeloverbeck/poker-unfolded/issues/180), the 85 painted portraits from round 5 moved here from `art/rounds/05-overhaul/elements/portraits` and replaced the 85 flat-colour PNGs (28.3 MiB) and 85 `.vectorcraft` tracings (93.1 MiB) from issues #96 and #152. Those superseded files remain in Git history; the five `brief.md` files stay here as the original pose and expression briefs.
- **How each face was painted.** For each member, Gemini first painted the face at ease in the painterly style of round 5 (soft brushwork, warm lamplight shading, dark ink outlines and a clear background). Every other expression was then repainted from that painted face at ease together with the earlier flat-colour drawing on a 4:5 canvas so Gemini would not squeeze the portrait. Where an arm ran off the frame, the canvas was extended on that side. Each member's 17 pictures were aligned to their face at ease so head, shoulders and clothes stay in place when a face changes.
- **Format and size.** The painted portraits are stored as WebP files (quality 95, exact lossless alpha, `method=6`), one per face: `<member>-<face>.webp`. All 85 together take about 26.3 MiB (down from 145.8 MiB as lossless PNGs, which would have pushed the self-contained binary well past round 5's growth budget and scaled poorly as more members join). The lossless round 5 PNGs remain in Git history at `3ba33c8`, and approved originals stay outside the repository.
- **Ordering more portraits in this look.** Follow [round 5's portrait notes](../rounds/05-overhaul/README.md#ordering-more-in-this-look) and [`scripts/next-picture`](../README.md#ordering-pictures): attach the member's painted face at ease from here and the drawing to repaint on a 4:5 canvas, widening the canvas on the side where a limb would otherwise be cut off. If a new portrait is wider than 1200 × 1502, declare its reach (`Reach::Left` or `Reach::Right`) in `members/src/lib.rs`; the window lays it out without new code.

## What the earlier sets taught (poses, framing and briefs)

These lessons came from commissioning the five members' original 17 expressions (then flat-colour cel shading traced in VectorCraft at 1200 × 1440) and still guide new briefs and replacements:

- **Hedvig came first.** Her seat is the smallest, and hardly anything shows in her manner. If 17 faces can be told apart on her, they can on the others.
- **At ease should not smile.** On the small sheet tile, a gentle smile looked nearly the same as amused, so Hedvig's amused face was given a broad grin and at ease stays calm.
- **Heads stay mostly straight.** Gemini kept every head upright where a brief asked for a small tilt, moving it only when the whole pose changed (bored, dozed off, far away). When a head must move, open the prompt with that movement alone.
- **Small-size readability.** Loose hair, spectacles, hands near the chin, horns or a prop (like Lucian's quill) tell faces apart where the tile is smallest.
- **Consistent identity and tone.** Attach the one face at ease (never a later copy) so skin tone, costume and lighting stay uniform across all 17 expressions.
- **Soft blushes fade out.** A single flat blush patch across the cheeks looked like a sticking plaster on Petronella and Caldra, so flustered blushes fade softly.
