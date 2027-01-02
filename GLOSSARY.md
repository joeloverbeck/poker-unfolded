# The Side Pot

Members play no-limit Texas Hold’em for fictional chips. Their results follow them from one evening to the next.

## Language

### The club

**Member**:
The person playing at the club, whether the human or a recurring character. A recurring character always takes the same **seat**, the one that their portraits are drawn for.
_Avoid_: Account, client

**Seat**:
One of the four positions at the table, in clockwise order. A seat can stand empty after a **member** leaves.
_Avoid_: Player, slot

**Lineup**:
The three characters who sit down with the owner for one **evening**, one at each other **seat**. The club draws it, never the same one twice in a row, and the owner can change it before sitting down. A seat that somebody leaves stays empty for the rest of the evening.
_Avoid_: Trio, roster, party

**Wall**:
Where the club hangs up to eight portraits for each **seat** in the hall. The owner sees how many **evenings** they have played with each **member**, reads about them and settles the **lineup** before sitting down.
_Avoid_: Gallery, roster

**Shared past**:
What two recurring characters have been through together, if anything. They can know each other without a shared past. Where they have one, it belongs to that pair, and each knows it from their own side. It comes to the table only when both sit there.
_Avoid_: Backstory, lore

**Open matter**:
Something in a **shared past** that the two have not settled. Only a pair with a shared past has open matters. The club draws one of them for an **evening**.
_Avoid_: Plot, running joke

**Evening**:
One visit to the club by the human **member**, from sitting down to leaving. **Buy-ins** and results are totalled per evening.
_Avoid_: Session, match

**Buy-in**:
Chips a **member** brings into play before a **hand**. Each addition counts toward that member’s cost for the **evening**.
_Avoid_: Reset, refill

**Stack**:
The chips a **member** has in play and has yet to commit. A stack can change from **hand** to **hand**.
_Avoid_: Bankroll, lifetime balance

**Top-up**:
A **buy-in** that brings a positive **stack** below 200 back to 200 between **hands**.
_Avoid_: Free refill

**Rebuy**:
A new **buy-in** of 200 chips after a **member** has lost their whole **stack**.
_Avoid_: Restart

**Account**:
One **member**’s **buy-ins** for the **evening** and the chips they took away on leaving. The second less the first is their net result.
_Avoid_: Balance, bankroll

**Evening record**:
The private account of one **evening**, kept on the owner's computer outside the repository: every deal, action and **line**. No **client** reads it.
_Avoid_: Save, log, public history

### Characters and talk

**Introduction**:
What a **member** lets the table know about themselves: their name, their appearance and what the others would know of them. The owner writes their own and checks the exact text before any **client** receives it.
_Avoid_: Profile, bio

**Line**:
One thing a **member** says in public text at the table, shown with its speaker.
_Avoid_: Message, bark, bubble

**Mention**:
A **member**'s name in a **line** that is said to somebody else.

**Expression**:
What a **member**'s face shows, chosen by whoever plays them from those that this character has. One goes with each **line** of theirs, and one stands while none is on show. Six **quiet faces**, such as a faint smile, are made for that.
_Avoid_: Emotion, emote

**Standing expression**:
The **expression** that a recurring character wears while no **line** of theirs is on show. They choose it with every answer, and it stands until their next one, also into the next **hand**. It may be honest or not, and the club never derives it from **private cards**.
_Avoid_: Mood, resting face

**Balloon**:
What shows a waiting **line** beside its speaker at the table: one whole sentence, or several short ones together. A long **line** takes several balloons, one after another.
_Avoid_: Speech bubble, bubble

**Exchange**:
A few **lines** in which **members** answer one another, during a **hand** or after it. It has a fixed most, so that play always goes on.
_Avoid_: Conversation, thread

**Voice**:
The way a **member** talks in their **lines**: how they put things, what they remark on, and how much they say. It lets the owner tell whose **line** it is with the name and face hidden, and it is text, never sound.
_Avoid_: Tone, style, persona

**Voice direction**:
The authored description of one character's **voice**, including how it shifts with pressure and listener and what the character never says.
_Avoid_: Voice guidance, style guide

**Speech sample**:
An authored **line** or short **exchange** showing how a character might speak in a stated situation. It illustrates a **voice**, and nobody at the club ever said it.
_Avoid_: Voice sample, example dialogue, script

**Character brief**:
The lasting authored account of one character: who they are, their life away from the club, their way of playing, their **voice direction** and their **speech samples**. The character's own part is the same in every **lineup**. What concerns another character is given only when both sit at the table.
_Avoid_: Persona, profile

**Client**:
The Claude Code or Codex program playing a character's **seat**. The **member** stays the same person when their client changes.
_Avoid_: Player, bot

**Seat brief**:
What a **client** is given before playing a character, on first sitting down and on every fresh start. It holds the club's rules with a description of the card room, the same for everybody. It also draws on the **character brief**, the **introductions**, tonight's **open matters** and what that **member** could know by then.
_Avoid_: Prompt, persona prompt

### A hand

**Hand**:
One deal played out, from posting the blinds to the last **award**.
_Avoid_: Round, game

**Live hand**:
A **hand** dealt from a deck shuffled for it alone, as opposed to a **staged hand**.
_Avoid_: Random hand, real hand

**Seed**:
The number that a **live hand**'s shuffle or an **evening**'s first button is drawn from. Whoever starts the hand can keep it for a replay, as the **evening record** does, and no **member** ever sees it at the table.
_Avoid_: Shuffle code, deck number

**Private cards**:
The two cards dealt face down to a **member**, known only to them unless a **showdown** reveals them.
_Avoid_: Hole cards, pocket, hand

**Board**:
The shared cards dealt face up in the current **hand**.
_Avoid_: Table

**Best five**:
The strongest five cards a **member** can make from their **private cards** and the **board** so far, starting on the flop. The **board** alone can supply all five on the river.
_Avoid_: Hand strength score

**Kicker**:
A side card in the **best five** that can decide a tie after the matching groups of cards are compared.
_Avoid_: Spare card

**Made hand**:
A **member**’s **best five** as the **board** now lies, named by its category in the **order of hands** and the ranks that matter, such as a pair of aces. A **hand** is a whole deal played out, while a made hand is five cards within one and can change with every new card.
_Avoid_: Hand, where it could mean the deal

**Order of hands**:
The nine categories a **made hand** can belong to, strongest first: straight flush, four of a kind, full house, flush, straight, three of a kind, two pair, one pair and high card. It ranks **made hands** and says nothing about the order in which **hands** are played.
_Avoid_: Hand rankings, hand values

**Dead button**:
The button at a **seat** that a **member** has left. The order of play still runs clockwise from there.
_Avoid_: Missing button

**Betting round**:
One turn of wagering around the table: before the flop, on the flop, on the turn or on the river.
_Avoid_: Street, phase

**Decision**:
The **moment** when one **member** must choose a legal action. It stays pending until that member commits one.
_Avoid_: Turn, prompt

**Showdown**:
The comparison after betting ends with at least two **members** still in the **hand** and the **board** complete. Both **private cards** of each remaining **member** become public together.
_Avoid_: End of hand

### Betting

**Target**:
The total a **member** must have committed in the current **betting round** to stay in the **hand**.
_Avoid_: Price, current bet

**Commitment**:
Chips a **member** has put in during the current **betting round**.
_Avoid_: Contribution for one round

**Contribution**:
Chips a **member** has put in over the whole **hand**.
_Avoid_: Commitment for the whole hand, investment

**Full increment**:
The least a raise must add to the **target** in the current **betting round**, unless the raiser goes all-in.
_Avoid_: Minimum raise

**Closed**:
Said of an action the rules bar a **member** from taking at their **decision**, as opposed to the actions offered. Their **view** still names it, with the rule that closes it. While a **line** waits at the owner's **decision**, the offered actions are closed until the owner reads the line or writes an answer. If the line came while they were writing, they must read it before acting with those words.
_Avoid_: Disabled, unavailable, locked

### Pots and settlement

**Main pot**:
The pot every **member** still in the **hand** can win. A short all-in caps it, and the rest goes to a **side pot**.
_Avoid_: The pot, once a side pot exists

**Side pot**:
A separate pool of chips contested only by **members** who contributed to that pool and stayed in the **hand**. A **member** who went all-in for less can still win the **main pot**.
_Avoid_: Extra winnings

**Return**:
Chips given back to a **member** because no rival matched them. A return is never an **award**.
_Avoid_: Refund, winnings

**Award**:
Chips a **member** receives from a pot at **settlement**.
_Avoid_: Winnings, payout

**Settlement**:
The end of a **hand**: **returns** first, then each pot’s eligible **members** and **awards**.
_Avoid_: Payout, resolution

### What a member knows

**Public history**:
The ordered record of what every **member** may know happened in a **hand**: blinds, actions, **board** cards, revealed **private cards**, **returns** and **awards**. The **top-ups**, **rebuys** and departures before the next **hand** close it.
_Avoid_: Action record, log, hand history

**Moment**:
One position in a **hand**’s **public history**.
_Avoid_: Step, snapshot, point in time

**View**:
Everything one **member** may know at a given **moment**: the public facts and their own **private cards**.
_Avoid_: Observation, perspective

**Help**:
The human **member**’s private, factual account of their cards, the **threats** to them, what the next card could do and how a hand came out, worked out from their **view** alone. What each action costs is shown where they act, outside help.
_Avoid_: Advice, coaching, hint

**Holding**:
**Private cards** that a rival could have, named in **help** as a possibility. It is never a statement about the cards anyone has, and it is two cards at most, unlike a **hand** or a **made hand**.
_Avoid_: Hand, range

**Threat**:
A **made hand** that a possible **holding** would give a rival on the present **board**, and that beats the **member**’s **best five**. It is never a statement about the cards anyone has. A **danger** is a next card, and a threat needs none. **Help** marks every row of the order of hands that has a threat, and shows some of them by kind, each with every holding that gives a rival one. A kind is one category of the order of hands, and the member’s own **made hand** with a higher **kicker** is a kind apart from any other in its category.
_Avoid_: Beating hand, better hand

**Improvement**:
A possible next card on the **board** that strengthens a **member**’s **best five**, even if only by giving them a higher **kicker**.
_Avoid_: Out, winning card

**Danger**:
A possible next card on the **board** that turns a **member**’s lead into a tie or a loss, or a tie into a loss, against the same possible **holding**. After it, what that holding makes is a **threat**. The same card can also be an **improvement**. **Help** tells only of dangers that would let a rival win who does not beat the member now, and never of a lead that would become a tie.
_Avoid_: Bad card, losing card

### The look

**Style plate**:
An accepted picture that shows how one kind of thing at the club is drawn, such as a room or a card. New pictures of that kind are made from it and judged beside it.
_Avoid_: Reference picture, sample, plate

### Checking the rules

**Staged hand**:
A **hand** with the cards and the other **members**’ responses chosen in advance to check rulings or try different choices. Which response applies depends on the actions taken so far.
_Avoid_: Scenario, tutorial
