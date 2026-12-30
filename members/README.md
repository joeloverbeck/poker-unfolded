# The members of The Side Pot

Everybody here is an original adult from a fantasy world of their own.

| Member | In a sentence | |
| --- | --- | --- |
| **Lucian** | Writes love letters for hire, and is engaged to three of the people who received them. | [Brief](lucian/brief.md), [introduction](lucian/introduction.txt) |
| **Hedvig** | Physician to licensed monsters, with eight fingers left. Nothing alarms her. | [Brief](hedvig/brief.md), [introduction](hedvig/introduction.txt) |
| **Casimir** | A duellist's second from a canal city, who has never yet let a duel happen. | [Brief](casimir/brief.md), [introduction](casimir/introduction.txt) |
| **Petronella** | A siege mage licensed for one spell a year. This year's met the wrong hill. | [Brief](petronella/brief.md), [introduction](petronella/introduction.txt) |
| **Caldra** | A dragon who was voted out as empress, and is buying her empire back piece by piece. | [Brief](caldra/brief.md), [introduction](caldra/introduction.txt) |

Lucian and Petronella share the seat at your left, and Casimir and Caldra the one at your right. So those who are easiest to confuse never meet. Hedvig sits across from you. That makes four lineups, and the [club draws](../README.md#the-note-on-your-last-evening) one for each evening.

**Spoilers.** Each brief has one part that is folded shut under the word "Spoiler". It is what the member keeps from the table. If you will sit at the table with them, leave it closed and meet it there. In a brief's source and in a pull request's list of changes, nothing is folded.

**What each file is.** Whoever plays a member is told of the character in two parts.

- `introduction.txt` is what everybody at the table reads before the first hand: at most 600 characters, in letters that the window's typeface has.
- `brief.md` is the member's own part: who they are, how they play and how they talk. Whoever plays that member gets it when their client starts, the spoiler included, and nobody else at the table gets any. It names no other member, because it is the same whoever else comes. Only a last part, "For whoever writes her", goes to no client. It says what sets her apart from the member who shares her seat.
- `company.md` has a part for each other member they can meet, with how the two talk, what sets the two voices apart, and the speech samples said to that one. Samples below the name of a matter come only with that matter.
- `known.txt` is the one sentence that the whole club has long known of a member.
- `pasts/` has a file for each of the eight pairs that can meet. It begins with what is long settled between the two, if there is such a thing, and both are always told of it. Then come the matters that stand open: what happened, and what it is to each of them. The club draws one for an evening. They are no spoilers, but they are nicer to meet at the table.

With the first question after you sit down, a member is told of whoever is there: the sentence that the club knows of them, what is settled between the two, tonight's matter from this member's side, and the part about them in `company.md`. Nobody is told what a matter is to the other one. Whatever is drawn, the two parts together have at most 2,061 words, which is as long as the longest brief was on 28 December 2026. What a member never does at the table stands in the club's rules, in `live-seats/`.

The [portraits](../art/portraits/README.md) lie with the rest of the art. `src/lib.rs` says which picture belongs to which face, which side a wider portrait reaches to (`Reach::Left` or `Reach::Right`), and has the one list of who sits where. Another member needs an entry there, these files, a past for each member they can meet, listed in `src/pasts.rs`, and 18 portraits for a side seat (two for `sincere`: facing you and toward the table) or 17 for the seat across. A wider portrait needs no new code in `window/`. The names of the two faces that only they have stand in `running-evening/src/talk.rs` and `words/src/talk.rs`. [People at The Side Pot](../docs/foundation/people.md) says what a brief has to hold.

**Where the voices come from.** On 26 December 2026 the owner chose the voices of Lucian, Hedvig and Casimir from three performed takes each, and picked every speech sample in `brief.md` and `company.md` from the lines that were performed. On 29 December they did the same for Petronella and Caldra. Petronella's voice joins two of her takes, and Caldra's is one take with the eye of another. The same day they picked the samples that everybody needs for whoever comes, shorter ones for Casimir, and two that replace older ones of Lucian and Hedvig. A new sample needs the owner's pick too.
