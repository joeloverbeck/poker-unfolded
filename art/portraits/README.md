# Portraits of the members

Lucian, Hedvig and Casimir have 17 faces each, for [issue #96](https://github.com/joeloverbeck/poker-unfolded/issues/96). They follow the [portrait procedure](../README.md#portraits-and-sources). Rounds [1](../rounds/01-table/README.md#what-the-selection-settles) and [2](../rounds/02-evening/README.md#what-the-selection-settles) settled where a face stands and how large it is, so this is no new visual direction. Petronella and Caldra have their face at ease, chosen in [round 4](../rounds/04-lineup/README.md#the-two-new-faces). Their other 16 are still to come.

| Member | Seat | Turned | Image brief | State |
| --- | --- | --- | --- | --- |
| **Hedvig** | across | facing you | [Brief](hedvig/brief.md) | All 17 are finished. On 26 December 2026 the owner looked at them at seat size, had the amused face replaced and went on to the next member. |
| **Lucian** | at your left | toward the table, to the right of the picture | [Brief](lucian/brief.md) | All 17 are finished. On 27 December 2026 the owner had the sincere face replaced and went on to the next member. |
| **Casimir** | at your right | toward the table, to the left of the picture | [Brief](casimir/brief.md) | All 17 are finished. On 27 December 2026 the owner looked at them at seat size and kept them all. |
| **Petronella** | at your left | toward the table, to the right of the picture | [Brief](petronella/brief.md) | The face at ease is finished. The owner chose it on 29 December 2026. |
| **Caldra** | at your right | toward the table, to the left of the picture | [Brief](caldra/brief.md) | The face at ease is finished. The owner chose it on 29 December 2026. |

**Hedvig comes first.** Her seat is the smallest, and hardly anything shows in her manner. If 17 faces can be told apart on her, they can on the other two. What her pictures teach goes into the other two briefs before their images are ordered.

## The faces

A member chooses among 15 for their own lines: at ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered, bored and sincere, and two that only they have.

| Member | Their own two |
| --- | --- |
| Lucian | mortally wounded, struck by inspiration |
| Hedvig | an examining look, a flat stare |
| Casimir | a salesman's regret, a little bow |

The window sets the last two: thinking and dozed off. No face says anything about cards.

## The frame

Every finished portrait is 1200 × 1440 pixels with a clear background, as the stand-ins are.

| Where it shows | Size on a screen of 3072 × 1728 | How much of it shows |
| --- | --- | --- |
| Hedvig's seat | 720 × 864 | All but the lowest sixth, which the table hides. Her balloon covers the left quarter while she speaks. |
| The seats at the sides | 1040 × 1248, and 850 × 1020 once [round 4](../rounds/04-lineup/README.md#what-the-selection-settles) is built | The table hides everything below the chin, and more of it toward the middle of the screen |
| A member's page in the hall | 576 × 691 behind an opening of 420 × 400 | Head and shoulders |
| A row in the hall | 234 × 281 behind an opening of 150 × 150 | The head |
| A row on the sheet between hands | 160 × 192 behind an opening of 116 × 116 | The head |

So a face has to work by the head alone. A raised hand helps only close to the chin.

## The same in every picture

- **Drawing.** Modern anime with flat colours: one base tone and one shadow tone for each colour, and closed outlines of even width in a very dark plum. No gradients, textures, glow or lettering. VectorCraft traces such a picture cleanly. In a trial on 26 December 2026, a flat stand-in with a clear background came out of its Image Trace with every shape closed and nothing left to cut away.
- **Light.** Soft and warm, from the upper left of the picture. The shadow tone lies on the right.
- **Eyeline.** At you, or for the two at the sides across the table. A brief names the faces that look elsewhere.
- **Identity.** One picture, the face at ease, is chosen first. Every other face is made from it.

## How a set is made

1. The owner asks Gemini for the face at ease and chooses one picture.
2. From that picture the owner asks for the other 16, four at a time, and chooses one of each.
3. Each chosen picture is traced and refined in VectorCraft and checked in FigCraft at the sizes above.
4. The owner judges at seat size whether the 17 can be told apart. If two look alike, another face replaces one of them, so that 17 remain.

**What it may ask of the owner,** for each member: one sitting for the face at ease, one for the other 16, one for replacements, and one look at the finished 17. If replacements don't settle it, the brief changes before any more images are ordered.

The pictures from Gemini stay outside the repository. The tracings, as VectorCraft files and PNGs, come in with the owner's choice recorded here.

## What Hedvig's pictures taught

- **All 17 traced cleanly** on 26 December 2026, with 46 to 67 colours each. Soft blushes became flat patches, and the plait, the spectacles and the scar kept their shapes. A coarser setting lost the light in her eyes.
- **Two things were mended.** The finest loose hairs broke into dashes, so they went before the tracing, except on the furious face. The sleeve of the examining look ran out of the picture at the left, and got an outline there.
- **At the table** each face reads beside her balloon, in the round 1 picture of the table in FigCraft. The hand of the examining look and the fist of the bored one stay in sight.
- **On the sheet** at ease and amused looked nearly the same. The owner had the amused face replaced by one with a broad grin, which reads at every size. So the face at ease should not smile.
- **Heads stay straight.** Gemini kept every head upright where the brief asked for a small tilt, twice for the amused face. It moved the head only for the bored and the sleeping one, where the whole pose changes. A face should rest on eyes, mouth, hair and hands.
- Gemini's pictures are a little taller than the frame. Scaled to its width, they lose a strip at the bottom and keep the space above the hair.

## What Lucian's pictures taught

- **At a side seat** the balloon stands clear of his face, and the table's edge runs just below his collar. A hand at the height of the face can be seen whole. One that holds something under the chin can't.
- **Seventeen of one man.** Hair that comes loose, a hand and a quill tell his faces apart where the picture is smallest.
- **One style.** With Hedvig's face at ease attached for the style alone, Gemini drew a different person in the same hand.

## The files

Each face is one VectorCraft file and the PNG exported from it, 1200 × 1440 with a clear background, named after the member and the face. The VectorCraft files are compressed, and carry neither the picture they were traced from nor a path on anyone's machine. The tracing is `imageTrace.makeAndExpand` with the preset "Auto Color", `noise` 24 and `colorDetail` 75, by colour. On Casimir's darker skin and hair that setting lost the light in his eyes and the edges of his moustache, so his are traced with the palette `fullTone`, `noise` 8 and `colorDetail` 100. That setting broke the thin lines on Caldra's horns into dashes. Hers and Petronella's are traced from the picture at 2400 × 2880, with the preset "Auto Color", the palette `fullTone`, `noise` 12 and `colorDetail` 90. The soft blush on their cheeks was made flat first, because it traced as a ragged patch. Petronella's freckles stayed.
