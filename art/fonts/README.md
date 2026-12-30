# Typefaces of the design studies

FigCraft loads the typefaces of [round 1](../rounds/01-table/README.md) with `text.loadFont`. The [window](../../README.md#the-window) has two typefaces built in. It uses Nunito for reading and writing and Sansita ExtraBold for the ranks on the cards, the club's name, and at the table for the name of a hand, the winner and the headings. A heading with a letter that Sansita lacks is in Nunito as a whole. Neither needs to be installed.

Every file is an unmodified copy under the SIL Open Font License 1.1, which permits redistribution with its licence text. `SHA256SUMS` lists each file's digest. Check them from this folder with `sha256sum --check --quiet SHA256SUMS`.

| Family | Files | Licence text | Where the copy came from | Used by |
|---|---|---|---|---|
| Alegreya | `Alegreya-wght.ttf`, `Alegreya-Italic-wght.ttf` | `Alegreya-OFL.txt` | Campaign Unfolded's `art/fonts`, where they are `Alegreya[wght].ttf` and `Alegreya-Italic[wght].ttf` | Alternatives A and E |
| Alegreya Sans | `AlegreyaSans-Regular.ttf`, `AlegreyaSans-Medium.ttf`, `AlegreyaSans-Bold.ttf` | `AlegreyaSans-OFL.txt` | Campaign Unfolded's `art/fonts` | Alternatives A and E |
| Nunito | `Nunito-wght.ttf` | `Nunito-OFL.txt` | Google Fonts repository `google/fonts`, `ofl/nunito/`, commit `ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9`, where the files are `Nunito[wght].ttf` and `OFL.txt`. Fetched on 2026-12-20. | Alternatives B, D, F, G, H and I |
| Sansita | `Sansita-ExtraBold.ttf` | `Sansita-OFL.txt` | [Google Fonts at the same revision](https://github.com/google/fonts/tree/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/sansita), `Sansita-ExtraBold.ttf` and `OFL.txt`. Fetched on 2026-12-30. | Round 5 |
| Kreon | `Kreon-wght.ttf` | `Kreon-OFL.txt` | Campaign Unfolded's `art/fonts` | Alternative C |
| Atkinson Hyperlegible Next | `AtkinsonHyperlegibleNext-wght.ttf` | `AtkinsonHyperlegibleNext-OFL.txt` | Campaign Unfolded's `art/fonts` | Alternative C |

The Campaign copies were taken on 2026-12-20 from [`joeloverbeck/campaign-unfolded`](https://github.com/joeloverbeck/campaign-unfolded/tree/bb41b2e0c94c128d0a4966e5ad59a9a0223d2672/art/fonts) at commit `bb41b2e0c94c128d0a4966e5ad59a9a0223d2672`, after its own `SHA256SUMS` passed. Each of the eleven files has the digest that folder records. Its README says where each came from in `google/fonts`. Only the two Alegreya file names changed.
