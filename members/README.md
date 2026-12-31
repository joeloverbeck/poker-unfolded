# The members of The Side Pot

Everybody here is an original adult from a fantasy world of their own.

| Member | In a sentence | |
| --- | --- | --- |
| **Lucian** | Writes love letters for hire, and is engaged to three of the people who received them. | [Brief](lucian/brief.md), [introduction](lucian/introduction.txt) |
| **Hedvig** | Physician to licensed monsters, with eight fingers left. Nothing alarms her. | [Brief](hedvig/brief.md), [introduction](hedvig/introduction.txt) |
| **Casimir** | A duellist's second from a canal city, who has never yet let a duel happen. | [Brief](casimir/brief.md), [introduction](casimir/introduction.txt) |
| **Petronella** | A siege mage licensed for one spell a year. This year's met the wrong hill. | [Brief](petronella/brief.md), [introduction](petronella/introduction.txt) |
| **Caldra** | A dragon who was voted out as empress, and is buying her empire back piece by piece. | [Brief](caldra/brief.md), [introduction](caldra/introduction.txt) |
| **Leopold** | A hare who has left eleven armies, and wants you for his alibi. | [Brief](leopold/brief.md), [introduction](leopold/introduction.txt) |
| **Gottlieb** | A dwarf who owns a mountain, has been dying for nineteen years, and puts you in his will. | [Brief](gottlieb/brief.md), [introduction](gottlieb/introduction.txt) |

Lucian, Petronella and Gottlieb share the seat at your left, and Casimir, Caldra and Leopold the one at your right. So those who are easiest to confuse never meet. Hedvig sits across from you. That makes nine lineups, and the [club draws](../README.md#the-note-on-your-last-evening) one for each evening.

**Spoilers.** Each brief has one part that is folded shut under the word "Spoiler". It is what the member keeps from the table. If you will sit at the table with them, leave it closed and meet it there. In a brief's source and in a pull request's list of changes, nothing is folded.

**What each file is.** Whoever plays a member is told of the character in two parts.

- `introduction.txt` is what everybody at the table reads before the first hand: at most 600 characters, in letters that the window's typeface has.
- `brief.md` is the member's own part: who they are, how they play and how they talk. Whoever plays that member gets it when their client starts, the spoiler included, and nobody else at the table gets any. It names no other member, because it is the same whoever else comes. Only a last part, "For whoever writes" them, goes to no client. It says what sets them apart from whoever shares their seat.
- `company.md` has a part for each other member they can meet, with how the two talk, what sets the two voices apart, and the speech samples said to that one. Samples below the name of a matter come only with that matter.
- `known.txt` is the one sentence that the whole club knows of a member. Nobody tells it as news.
- `src/pasts.rs` says once for each pair who can meet how long they have known each other. For the first five members it is "for years", and all their pairs have a shared past. Leopold has come "on and off for years". He shares a past with Hedvig and with Lucian, and none with Petronella or Gottlieb. Gottlieb has come "for years". He shares a past with Hedvig and with Caldra, and none with Casimir.
- `pasts/` has one file per shared past. It begins with what is settled between the two, if there is such a thing, and both are always told of it. Then come the matters that stand open, with what happened and what it is to each of them. The club draws one for an evening. They are no spoilers, but they are nicer to meet at the table.

With the first question after you sit down, a member learns how long they have known each of the others here tonight, what the club knows of them and how they get on. For a pair with a shared past, each hears what is settled and tonight's matter from their own side alone. Otherwise both hear that nothing is open between them. Whatever is drawn, the two parts together have at most 2,061 words, which is as long as the longest brief was on 28 December 2026.

The [club's rules](../live-seats/src/asked.rs) let members mention looks from an introduction, answer a face, guess how somebody feels and invent a story about their life elsewhere that they can deny. They can say what they thought of a hand once it ends. Nobody gives advice during a hand or lessons afterwards.

The [portraits](../art/portraits/README.md) lie with the rest of the art. `src/lib.rs` says which picture belongs to which face, which side a wider portrait reaches to (`Reach::Left` or `Reach::Right`), which [frame](../art/rounds/06-wall/elements/frames) a member has on the wall, and has the one list of who sits where. Append each newcomer at the end of their seat’s list, in joining order. They need their own entry, their own files, a pair in `src/pasts.rs` for each member they can meet (use `None` for no shared past), and 18 portraits for a side seat (two for `sincere`, facing you and toward the table) or 17 for the seat across. A wider portrait needs no new code in `window/`. The names of the two faces that only they have stand in `running-evening/src/talk.rs` and `words/src/talk.rs`. [People at The Side Pot](../docs/foundation/people.md) says what a brief has to hold.

**Where the voices come from.** On 26 December 2026 the owner chose the voices of Lucian, Hedvig and Casimir from three performed takes each, and picked every speech sample in `brief.md` and `company.md` from the lines that were performed. On 29 December they did the same for Petronella and Caldra. Petronella's voice joins two of her takes, and Caldra's is one take with the eye of another. The same day they picked the samples that everybody needs for whoever comes, shorter ones for Casimir, and two that replace older ones of Lucian and Hedvig. Leopold's voice and most of his samples come from an audition of the owner's. On 31 December they told his lines from Lucian's, Casimir's and Hedvig's without names, and picked the samples that were missing: four of his, one of Hedvig's to him and two of Lucian's. Gottlieb's voice and most of his samples come from that audition too. The same day the owner told his lines from Petronella's, Hedvig's and Caldra's, and picked eleven samples: five of his, two of Hedvig's, three of Casimir's and one of Leopold's. A new sample needs the owner's pick too.
