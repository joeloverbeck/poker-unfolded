# Poker Unfolded

Welcome to **The Side Pot**, a private poker club for adventurers between jobs. Sit down to no-limit Texas Hold’em with three people who have their own reasons to win, and a long memory for how they lost. Follow your best five cards as the board changes. Decide for yourself whether the woman who just bet her saddle money is bluffing.

**You can spend an evening with Lucian, Hedvig and Casimir**, whom Claude Code and Codex play on your own subscriptions. [An evening in live company](#an-evening-in-live-company) takes you from a clean checkout to your first one. This public repository holds the foundations of the Ubuntu desktop game, its accepted cash-game rules, the game that applies them, and the [window](#the-window) at the illustrated table. A program of its own plays one prepared hand in that window, along any legal line, through the river or until everyone else folds, and needs no client and no account. The game is a Rust library with no screen. It runs a whole evening, shuffling a deck for each hand or dealing cards you have chosen. Between hands the button and the blinds move on, and members top up, rebuy or leave. It can also explain a hand from one member’s view alone. Another program, for trying an evening and its pace, opens [the club's hall](#an-evening-with-scripted-members), where you introduce yourself, and then plays shuffled hand after shuffled hand with members who follow a script. The owner selects the next work through [GitHub Issues](https://github.com/joeloverbeck/poker-unfolded/issues).

## Where decisions live

- [The club](docs/foundation/club.md) covers the experience, fictional stakes and how the owner will judge it.
- [Reading a hand](docs/foundation/play.md) walks through a hand where your nine stops counting. It sets the limits of the help.
- [Cash-game rules and worked hand](docs/rules/verification.md) provides the accepted rules, staged reading and verification.
- [People at the table](docs/foundation/people.md) covers introductions, character play, conversation, knowledge and returning to the club.
- [The members](members/README.md) lists who belongs to the club, with a character brief and an introduction for each.
- [Engineering](docs/foundation/engineering.md) covers shared code and tooling, evidence, and the order in which changes land.
- [Art direction](art/README.md) governs studies, editable sources and the owner's choice before a spec or ticket.
- [Root instructions](CLAUDE.md) route contributors to the relevant decisions and the [constitution](docs/principles/principles-for-repos.md).

## An evening in live company

`side-pot/` is the club as you play it. **Lucian** sits at your left, **Hedvig** across from you and **Casimir** at your right. An official client on your own subscription plays each of them, in a session of their own all evening: Claude Opus 5.6 in Claude Code plays Lucian and Casimir, and GPT-6.2 Sol in Codex plays Hedvig, both at high effort. Nothing leads from this program to a scripted member.

**Install** what [the window](#the-window) needs, [rustup](https://rustup.rs), tmux, Claude Code 2.1.358 and Codex 0.180.0. Poker has been checked with exactly these two versions and starts no other. Checking them on your computer also takes `strace`, `socat` and `openssl`. Then, in the checkout:

```sh
cargo build --locked --release --package side-pot
install -D target/release/the-side-pot target/play/the-side-pot
cargo test --locked --package live-seats --test clients -- check claude codex --record
```

The last command takes about two minutes. It runs both clients as Poker does, against a fake model on this computer, without your sign-ins or your allowance. Only a client that has passed it may take a seat.

**Sign in and confirm, once for each client.** The club has homes of its own for the clients, so this changes nothing in your own Claude Code or Codex, or in another game:

```sh
target/play/the-side-pot sign-in claude
target/play/the-side-pot sign-in codex
target/play/the-side-pot confirm-no-charges claude
target/play/the-side-pot confirm-no-charges codex
```

Use your Claude subscription and your ChatGPT plan. Anything that bills by use is refused. Before you confirm, look at your accounts, because no client tells Poker how they are set. At claude.ai, under Settings and Usage, extra usage has to be off. At chatgpt.com, under Settings and Usage, the balance of credits has to be zero and automatic reload off. The confirmation holds for one version of a client, so you give it again when Poker moves to another.

**Start** it from any folder with `target/play/the-side-pot`. From then on you press only **Sit down**. The [hall](#an-evening-with-scripted-members) and the table work as described below. Claude Code waits in the hall, ready. Codex cannot wait without a first message, so for Hedvig **Here** means that Codex has passed its checks, and it starts when you sit down. Before that nothing goes to a model.

**If somebody cannot come,** their page says why and what to do: the client is missing, is another version, has not passed its check, is not signed in, has no confirmation about charges, or never connected to the table. **Call again** makes one more attempt. Both clients can update themselves. Then the page says that Poker has to be checked with the new version first. That is the work of a development session, which also moves the pin, and afterwards you confirm again.

**If somebody dozes off,** press **Wake** beside them. The first press has their own session go on, in a client that is started again if it has ended. If that was not enough, the next press starts a fresh session with the same person's brief, the same company and matters, their cards and what they could know. An answer from the session before no longer counts.

**A usage limit** looks like dozing off too. The member answers no more, and an attempt to wake them says that their client is running but nothing comes from it. See at claude.ai or chatgpt.com, under Settings and Usage, what is left. If it is nothing, wait for the time that this page names, and wake them then or end the evening. The hand stays where it is. If something is left, press **Wake** once more for a fresh session. It can also be that your sign-in no longer holds. Then sign in again with the command above, also where the club still has a sign-in. Poker cannot tell these apart, because it reads nothing off a client's own window that could show a member's cards. It never goes on at a price and never gives the seat to another client.

**What leaves this computer** stands on every page of the hall. It was compared with what both clients told a fake model. Beside their models, Claude Code also called on `raw.githubusercontent.com`, and Codex on that, `api.github.com` and `ab.chatgpt.com`. The check refuses those calls, so what they would carry is not known.

**Where things lie.** Everything is in the folder `poker-unfolded` of your data folder, which only you can read, beside [your introduction](#your-introduction-on-this-computer) and [the records](#the-record-of-an-evening):

- `clients/` holds the homes of the two clients with your sign-ins and their transcripts.
- `sessions/` has a folder for each evening, with one for each session in it and a file with what the session was told first.
- `last-evening.txt` is a small [note](#the-note-on-your-last-evening).

The first two spoil the evening: they hold the members' cards, and their briefs with what they keep from you.

The two Claude Code seats share one signed-in home, `clients/claude`. The transcripts of Lucian's and of Casimir's sessions both lie there, and only the list of tools that a session is given keeps it from reading the other's. The owner has accepted this. Hedvig has a Codex home of her own for each evening, which her fresh sessions share.

The clients run in windows of a tmux server of Poker's own, which show the members' cards. They close when the evening ends, when you close the window and when the program breaks off. Poker touches no program that it did not start. To delete the transcripts, close the program and run this. It also takes back your sign-ins, your confirmations and the passed check, so do all of [these steps](#an-evening-in-live-company) again before the next evening:

```sh
rm -rf -- "${XDG_DATA_HOME:-$HOME/.local/share}"/poker-unfolded/{clients,sessions}
```

`side-pot/` says who plays whom, brings the [members](members/README.md) to the window and draws what stands open between them. Each session starts with the club's rules and its own member's part. What that member knows of the others comes with the first question, once you have sat down. `live-seats/` puts a question into words, hands it to a session through the one tool server that the session has, and reads the answer. It starts, wakes and closes the clients with the family's shared packages. It holds no rule of poker and no character, and everything but `side-pot/` builds without it. A question holds what happened and what was said since that member was last asked, their own cards, the table, and what they may answer, with what each choice costs. What the member may not know is left out before a question is put into words. `cargo doc --open --package live-seats` describes it.

## The game

`src/` is the game and `tests/game/` tests it. Nothing else in the program decides by the rules, and one public type, `Evening`, is the way in. From one member's view of a hand, `Help` works out what they can be told about their cards, choices and costs. `cargo doc --open` describes both, and `cargo run --example staged_hand` prints what help says at each stage of the [staged hand](docs/rules/first-hand.md) to the member at seat A. The tests in `tests/game/` use only that public interface. An expected value cites the [answer key](docs/rules/worked-answers.md), or is labelled as derived by hand from the [rules](docs/rules/house-rules.md). Three kinds of test are exceptions. Two checks compare what `Help` lists with the game's own showdowns and best fives, so they show only that the two agree. Tests that replay a hand or play whole evenings at random check only what the rules keep true whatever happens. The tests of a live deal take the shuffled deck from the pinned package, the only source for it. `cargo test --release --test game larger_sweep -- --ignored --nocapture` plays 100,000 more random evenings in six minutes or more.

`tests/second_reading/` is a second program for the rules. The first version's reviewer wrote it from the [rules](docs/rules/house-rules.md). It plays random evenings beside the game and compares the blinds, turns, costs, sizes, settled pots and awards, and on random boards which holdings and cards `Help` lists, what it says a holding wins with, which kinds of hand it shows as beating the member now, and which next cards it shows as the one that hurts most and the one that helps most. Its [documentation](tests/second_reading/main.rs) says what it leaves out and where each part comes from. Agreement shows that two readings of the rules match, so the answer key still decides what is right. `cargo test --release --test second_reading -- --ignored --nocapture` runs it in seconds, and it runs only on request.

The shuffle is `unfolded-random` from the family's [shared repository](https://github.com/joeloverbeck/unfolded-tabletop), the only dependency that the game itself is built from, pinned in `Cargo.toml` at one full revision. Whoever starts a live hand brings its seed, and can keep the number to replay the hand. The game keeps no seed and shows none. The generator is not cryptographic. The documentation of `Seed` says what that means for concealed cards.

## The window

`window/` opens the table of [art direction G](art/rounds/01-table/README.md) on an Ubuntu desktop with X11 or XWayland and a Vulkan driver. You sit at seat A of the [staged hand](docs/rules/first-hand.md), with Bram, Calla and Dorn. Build it in the checkout and put it in a place of its own, then start it from any folder:

```sh
cargo build --locked --release --package poker-window --bin poker-window
install -D target/release/poker-window target/play/poker-window
target/play/poker-window
```

`target/play/` holds the program that the owner starts, and only the second command writes there.

The program holds its pictures and its typeface, and needs no other checkout, editor, client or account. It fills the screen. F11 changes to a window with a title bar and back. **Continue** shows one public event at a time and never answers for you. At your decision, fold, check, call, or choose an amount and bet or raise. Setting an amount only shows what it would cost. A press that the rules do not allow, or that comes out of turn or twice, places nothing, and the line above the buttons says why. The table shows each member's chips in this round and in the whole hand, the pots, any chips that go back, the cards shown at the end, the awards and the closing stacks. **Help** opens a sheet with all that it has to say of the moment. Across its head stand the name of your hand, your best five and a sentence about them, and after a fold that sentence begins with it. The order of hands stands in the middle, with yours marked from the flop on. On the flop and the turn its left side shows what could beat you now, and its right side shows what the next card could do. Each side has up to two comic panels, and each panel points at the row of the hand it names. A coral one with spikes shows a rival’s hand and a gold one with rays shows yours, as the label in its corner says. The panels on the left are the hands that could beat you: the strongest kind of hand that beats yours, and the one just above yours. Your own made hand with a better side card counts as a kind of its own. Each panel draws every holding that makes its hand, names the hand, and says why it would beat you, or which card would beat which of yours. A name that begins with “At least” means that some of those holdings make more. The panels on the right stand with the stronger hand on top, or the rival’s when both are in one row. The coral one has the card that would hurt you most, a rival’s cards beside it. The gold one has the card that would help you most, and says so when everyone could use it. Arrows climb from your row to the one that this card would take you to, which has a star and a dashed edge. Nothing climbs when the card improves your hand within its row. When every card on the gold panel would also let a rival win, a coral piece torn out of its foot says so in a line that begins with “but”. When only some of them would, the line names those, unless the coral panel shows them already. If the rival’s hand is in the same row as yours would be, the piece points at it too, unless both panels already do and a third pointer has no room there, as at the top row. If it is in a higher row, the piece has no pointer, and the order of hands is torn open from there down, under a tag that says “a rival, same card”. If the cards could give a rival different kinds of hand, the piece points at none. The next card has a mint edge and a rival’s cards have a coral one, and a small suit with a stroke across it does not count. These examples follow fixed rules and never say how likely a card is. When no next card would do either, a plain plate says that. On the river, and from the flop on after a fold, both sides show up to four kinds of hand that beat yours, read across from the strongest. A side with none says so. Before the flop both sides show what the board could give your two cards: a pair or three of a kind on the left, and on the right a flush, or a plain plate that says it would need four more of one suit. Once the hand is over, the hands shown and the pots take the two sides, or the pots alone if nobody showed cards. The sentence at the head and a side with sentences scroll when they hold more than they show, and a scrollbar beside them shows how far. Panels never scroll. Their cards get smaller when they need the room. What each choice costs, and why a raise is closed, stands beside the buttons instead. **Look back**, at the top right, shows the hand as you saw it at an earlier moment, read-only, Help included, and its arrows step to earlier and later moments. **Back to now** returns to the live moment with what you typed, the waiting sentence and where you were reading. **Leave after this hand** says that you will go once the hand is over, and a second press takes it back. Once it is over, **Play again** deals the same hand afresh, and **Leave** closes the window. Nothing is saved: opening the window again deals the same hand afresh.

The hand is labelled as staged because its cards are chosen and the others' answers are prepared. `staged-hand/` holds both. A prepared answer sees only what its member may know, and the game judges it like yours. An answer is prepared for every decision that Bram, Calla or Dorn can reach. If one were missing or illegal, play would stop and say so, and nobody would be folded or checked for them.

Bram, Calla and Dorn also have a few prepared lines, said on events everyone saw, so they tell you nothing the table does not show. One sentence waits at a time beside its speaker. **Next** or a fresh press of **Space** reads it into Table Talk, where everything said stays to be read again. Both do this only while Help is shut and the table is neither paused nor looked back at. Space also reads while the keyboard is in the amount field, which takes only digits, and in the reply field it is a letter. A held key reads one sentence, and Space never places, sends or continues anything. Typing in the reply field and pressing Enter puts your words in Table Talk, and nobody acts on them. A reply answers the waiting sentence, and the rest of that speech goes to Table Talk. At your decision a waiting line comes first: until you have read it or replied, fold, check, call, bet and raise are closed, and the line above them says whose it is. The amount can still be set, and it stays. A press on a closed button places nothing and reads nothing. **Pause** stops everything until **Resume**, and keeps what you have set, typed and are reading.

When the window is slow, several presses can reach it in one frame. It takes them in the order they came, one click or one run of typed keys to a frame, so each meets what the one before it left on show. `window/src/arrivals.rs` does this, and says why Enter and Space can go with the click before them.

`window/` depends on the game, `running-evening/`, `staged-hand/`, `words/`, `files/` and `evening-record/`. The game depends on no other package here. The window draws the game's public views and submits your actions. It decides nothing by the rules. The sentences that tell you the game's facts are made in `words/`, a package that needs no screen, so `scripts/check` tests them. Words written in `window/` itself, such as those of the action area, are tested only by `scripts/check-window`.

### An evening with scripted members

`scripted-evening/` is a program of its own. It opens the club's hall, and plays shuffled hands one after another once everybody has sat down. Bram, Calla and Dorn act by themselves, each after 4 to 14 seconds. They follow the script in `scripted-members/`, so the window says that they are scripted, and how well they play means nothing. What they say was written for that script and is nobody's own voice. Neither the program above nor the one for an [evening in live company](#an-evening-in-live-company) can reach them, and `scripts/check` keeps it so. Start it from the checkout:

```sh
cargo run --locked --release --package scripted-evening
```

The hall follows [direction M](art/rounds/02-evening/README.md#what-the-selection-settles). A sheet lists you and the three members who come tonight and opens one page at a time, yours first. There you write the name that the others call you by, of at most 24 characters, and an introduction of at most 600: how you look, and what they would know of you. They get exactly these words. Nothing is filled in but what you wrote here before. Without a name you cannot sit down, and the page says so. The introduction can stay empty. **What leaves this computer** stands on every page. Here it says that nothing does.

The page of a seat follows [direction AA](art/rounds/04-lineup/README.md#what-the-selection-settles). A row of faces shows everybody who takes that seat, with **tonight** under the one who comes, and pressing a face opens that member's page below it: their portrait, their seat, who plays them and their own introduction. On the page of somebody who does not come tonight, a button such as **Ask Petronella tonight** calls them in place of the one who would have come. You can ask as often as you like until you sit down, also in place of somebody who cannot come. The other two stay as they are. So far the club has one member for each seat, so each page shows one face and no such button.

Each member is on the way, here, or unable to come. Whoever has not arrived two minutes after the call is unable to come, and so is whoever is refused, at once. Their page says why and what you can do, and **Call again** makes one more attempt. Bram and Calla are here at once, and Dorn comes after 20 seconds. You can say how each of them comes: `now`, `late`, `again`, which is only when called again, or `never`:

```sh
cargo run --locked --release --package scripted-evening -- --calla again --dorn never
```

**Sit down** fixes your introduction and who comes for the evening. Before that nobody is asked anything. You need not wait for the last member: you then sit at the table with nothing dealt, and each takes their seat as they come and may say something. Whoever takes a seat gets the introductions of all four. The first hand is dealt once all three sit there and you have read every line. If somebody cannot come, call them again from the table, or leave. If somebody dozes off while taking their seat, the table says so, and you can wake them or leave. **Practice hand** opens the staged hand, and **Back to the hall** returns from it. **Not tonight**, or closing the window in the hall, ends the program without a question. One evening is on at a time: a second window says so and offers only the practice hand, until the first evening has ended or its program has.

Once the hands begin, you press nothing to see what the others do. Each action stays on show for at least a second, and new cards and each pot that is won for two. Help, **Look back** and **Pause** hold the evening where it is: what comes meanwhile waits until you are back. The mark **Deciding** stands by whoever has to act, and on the sheet between hands by whoever is asked to buy in again. **Thinking** stands by whoever looks for something to say. At the table a member who has folded or is all-in keeps that mark, and the line beside **Table Talk** says who thinks. Play goes on without the words of whoever looked for something to say for two minutes. At the end of a hand the winner is named above the board, the cards that won the last pot have gold edges, and why each pot went where it did stays to be read. Two seconds later **Continue** leads to the sheet between hands. Every hand goes into [the record of the evening](#the-record-of-an-evening).

The sheet shows the table as a picture, how the hand came out, and for each person their chips, what this hand and the whole evening changed for them, and what they do now. **Top up** brings your chips back to 200, and with none left you can **Buy in again for 200**. Neither changes what you have won or lost tonight. The members say with an answer whether they stay, top up or go home after the hand, and only one without chips is asked. Whoever is going home shows as going home at once and stays at the table until the talk after the hand ends or you press **Deal**, so they can still be spoken to and answer, and then leaves with their whole stack. **Deal** is all that has to be pressed and never waits for a goodbye. While somebody still decides, it holds the next hand and says for whom, and a second press takes it back. When everybody else is going home, **Deal** stays closed and the evening ends by itself once the last words are heard. The picture opens the table as the hand left it, and **Back** returns to where you were reading. **Pause** holds everything here too, a deal that waits included. The place of whoever has gone home stays empty.

**Dozing off and waking.** A member's mark reads **Dozed off** after two minutes without the answer that play waits for, after three refused answers in a row, or at once when whoever plays them says that their session has ended. Nobody acts, folds or buys in for them, and an answer that still comes counts. At the table **Wake** stands beside the mark, and whoever has folded or is all-in keeps that mark with **Wake** beside it. On the sheet **Wake** stands with their name in their row. One press is one attempt, which shows as **Waking…** until it is over, and nothing is tried again by itself. The first attempt has their session go on. If that was not enough, the next one starts a fresh session, which is told what the member could know: the introductions, public play and what was said since they came to the table, and their own cards. Whatever the session before it still answers no longer counts. Whoever is woken comes back to their seat first and is then asked again what is still open. If an attempt fails, or nothing has come of it in two minutes, their place says why. A hand waits at the decision of whoever sleeps, and meanwhile **End the evening** stands at the top beside **Look back**. **Deal** waits for them and names them. Between hands **Go on without them** has the member leave at once with their whole stack.

You can try this with the same options. With `dozes` a member's session ends over their second decision, and **Wake** brings them back. With `fresh` the first attempt fails, and the second brings a fresh session. With `gone` it ends after a hand, and nothing wakes them. An option can be given twice, once for how they come and once for this:

```sh
cargo run --locked --release --package scripted-evening -- --bram dozes --calla fresh --dorn now --dorn gone
```

A member can say something as they act: one line of at most 200 characters, with the face they put on and whom they say it to. It comes on show beside them together with the action, one sentence at a time with a count, and play stops there until you have read it. **Next** or **Space** goes on to the next sentence, and from the last one to the game. A reply of yours reads the whole line. At your decision you act once you have read it, as in the [practice hand](#the-window). A sentence that is longer than its balloon scrolls there, and on the sheet the whole line stands at once. Whoever is spoken to may answer, and after two more lines play goes on, unless you reply: that begins a new exchange. Call a member by name—set apart by a comma, or alone at the start or end of a sentence—and they are asked first, ahead of anyone only mentioned. Where several are called out, or none is called out and several are named, they are asked in the order of their names within what an exchange allows. Without a name it is whoever said the line on show. Otherwise the latest line decides: a member who spoke to you, to several including you, or to the table; or, after a line of your own, whoever was asked first after it, also if they had nothing to say. If nobody has spoken, if the latest line was only between other members, or if that member has dozed off or left, it is whoever has been silent longest. The line itself stays to everybody. You need not wait for whoever is still thinking of an answer before you act, and an answer that comes too late is never shown. A line that comes while you type is still to be read when you have sent your words. An email address, or a sign that the typeface does not have, cannot be said, and the window says why. **Table Talk** keeps everything said tonight and scrolls beside its scrollbar. After a hand the sheet has the talk and the field instead, and the members say up to four lines, first the one whose chips changed most. **Deal** reads the line on show and waits for nobody who only looks for something to say. A line that was already on its way goes into Table Talk. Words change nothing in the game, and nothing checks whether they are true.

**Faces.** A member with portraits of their own wears the face of their line until you have read it, and they look thoughtful or asleep while they think or have dozed off. Otherwise they are at ease. Nothing reads a hand to choose a face. Bram, Calla and Dorn have no such portraits. What is drawn of them at the table never changes, so here a face stands only in words, such as “sly, to Bram”. The [portraits](art/portraits/README.md) of Lucian, Hedvig and Casimir are built into the package in `members/`, and you see them on [an evening in live company](#an-evening-in-live-company).

To leave before the first hand or between hands, or to close the window at any time after you sat down, ends the evening for everyone, so the window asks once. **Leave after this hand** asks nothing, and a second press takes it back. If you end the evening in the middle of a hand, that hand counts for nobody. The same sheet then shows what everybody bought in for, took away, and won or lost. It also comes when everybody else has gone home. A click within 0.4 seconds of such a change does nothing, because it was meant for what was there before.

`running-evening/` runs such an evening without a screen: whom to ask next, when each event is due, who may speak and how long the talk goes on, what a late, repeated or illegal answer does, and how whoever has dozed off is woken. It also keeps what each member said they will do after the hand, a deal that waits, and what everybody bought in for and took away. It asks for every answer through one contract for a seat, `Seats`, and hands over only what that member may know. It takes the time from its caller, so its tests never wait. For the record it gives out everything that happens, in order, and what the table did not see apart from what it did. The window sleeps until the next event is due or a live member is heard of, and draws nothing in between.

#### Your introduction on this computer

`files/` keeps your name and your introduction in one text file, `introduction.txt`, for the next time. It lies in the folder `poker-unfolded` of your data folder, which is `$XDG_DATA_HOME`, or `~/.local/share` where that is not set. Only you can read it. It is replaced as a whole when you sit down, go to the practice hand, or leave the hall, if you have changed anything. The one before stays beside it as `introduction.txt.previous`. If the file cannot be read or written, your page says why, and what you typed stays there. Two empty files lie there too: `introduction.txt.lock`, and `evening.lock`, which the program of an evening holds while it is on.

To remove both introductions, close the hall and run this:

```sh
rm -f -- "${XDG_DATA_HOME:-$HOME/.local/share}"/poker-unfolded/introduction.txt{,.previous}
```

#### The note on your last evening

Each two members have several matters that stand open between them, and the club draws one for an [evening in live company](#an-evening-in-live-company). So that it is another one the next time, the program writes the names of tonight's matters into `last-evening.txt` when you sit down, beside your introduction. The file has a line for each two members at the table, and nothing that was said, dealt or won. Only you can read it. It is replaced as a whole, with the one before beside it as `last-evening.txt.previous` and an empty `last-evening.txt.lock`. **Not tonight**, closing the window in the hall, the practice hand and an evening with scripted members leave it as it is. If it is missing or damaged, or cannot be written, you play all the same, and the club draws among all the matters.

To have the club forget it, close the program and run this:

```sh
rm -f -- "${XDG_DATA_HOME:-$HOME/.local/share}"/poker-unfolded/last-evening.txt{,.previous}
```

#### The record of an evening

Every evening leaves a private record on this computer. It lies in the same folder `poker-unfolded`, under `evenings`, in a folder of its own that is named for the date and time you sat down, such as `evenings/2026-12-27-2130`. Only you can read it. It holds two text files:

- **`evening.txt`** is the one to read. It has the date, who sat where and who played them, the introductions, and each hand as the table saw it. It has every line with who said it, to whom and with which face, each top-up, each buy-in and who went home. It says how long each member took to answer, who dozed off and how they came back. The totals stand at the end. A card that was not turned up for everybody is not in it, and that goes for yours too.
- **`evening-with-every-card.txt`** spoils the evening. It is the same account with every private card, the seeds of the decks, each question as it was put to a member, and every answer, also the refused ones with the reason. After an evening in live company it holds every word that was sent to each session, so also the briefs, with what the members keep from you and what stands open between them. Its lines that begin with `=` hold the seeds and everything the game has taken, in order, so the same evening can be played again from them.

Both files are written as things happen. If the program is killed, everything up to then is there, and both end by saying that the evening broke off. A hand that you cut short is shown as far as it went, and marked as counting for nobody.

If the record cannot be written, for instance because the disk is full, play pauses and says why. It is tried again every two seconds, and once it works play goes on with nothing missing from it. You can end the evening meanwhile. The practice hand leaves no record.

`evening-record/` writes both files from what `running-evening/` gives out. It has no way to read them, and nothing of them goes into a question to a member. To delete the records of all evenings, close the program and run this. To delete one, remove its folder.

```sh
rm -rf -- "${XDG_DATA_HOME:-$HOME/.local/share}"/poker-unfolded/evenings
```

### Checking the window

`scripts/check-window` lints `window/`, `scripted-evening/` and `side-pot/`, and tests `window/` and `side-pot/`. The tests run the window's own app, with Bevy's layout, pointer and fields, and open no window. Those of `side-pot/` play the owner's evening with stand-ins for the clients. So they do not show that the program starts, what it draws, or that it wakes by itself once it has slept. Whoever plays it sees that.

Bevy is pinned at the family's version, with the `wgpu-hal` that the family patches for it. `tests/shared_tools.rs` checks both in `Cargo.lock`, and that every manifest names the same revision of the shared repository. To take the window's adoption back, remove `window/`, its workspace member, the `[patch.crates-io]` entry and that test together.

## Checking a fresh checkout

Run `scripts/check` on Ubuntu with Bash, Git, jq, ShellCheck, unzip, [rustup](https://rustup.rs) and [Lychee](https://github.com/lycheeverse/lychee) 0.24.2. `rust-toolchain.toml` pins Rust 1.100.0, which `rustup toolchain install` installs in this directory. To install the link checker with Cargo, run `cargo install lychee --locked --version 0.24.2`. Then run `cargo fetch --locked` once, with a network connection, to get the shared packages at the revision that `Cargo.lock` names, and the crates.io packages that the development tools and the window need. GitHub Actions runs `scripts/check` on pull requests and pushes to main.

The check runs offline once those tools are installed and those packages are fetched. It formats everything, and lints and tests the game, the running evening, the scripted members, the staged hand, the window's sentences in `words/` and the owner's files in `files/` with the locked dependencies, each by itself. It fails if any of them is built or tested from anything that draws, opens a window or runs a client. It lints and tests the package with the members' briefs and portraits, the record of an evening in `evening-record/`, the live seats in `live-seats/` and the owner's [command for ordering pictures](art/README.md#ordering-pictures) in `next-picture/` too, the live seats with stand-ins for the clients. It only formats `window/`, `scripted-evening/` and `side-pot/`, and says so at the end: the window's build does not fit in the hosted job's five minutes, so run `scripts/check-window` after a change to the window or to what it uses. Neither script runs an installed client. After a change to how Poker starts one, run [the check of the clients](#an-evening-in-live-company) again, or no member can come. It fails when an accepted rule file differs from the SHA-256 it records, until the game and its tests are brought into line with the change. It verifies Git integrity, instruction and skill links, required foundations, cash-game rules and constitutional files, the four art server registrations, ShellCheck cleanliness under `scripts/`, local Markdown links and whitespace. It searches every tracked or new file, the contents of zip archives and the targets of symbolic links, and refuses a personal path or a file link. It also refuses a study typeface or licence text that differs from `art/fonts/SHA256SUMS`. Keep the Codex art blocks in JSON order, with one line each for the command and arguments. The language check catches common source extensions and script interpreters. Review embedded code and unusual formats against the [language policy](docs/foundation/engineering.md).

[Art setup](art/README.md) is only needed for visual work. Keep the credentials, conversations and records of your evenings outside this public checkout, where Poker puts them.

For an unfinished interview or a pending spec, see [local handoffs](docs/agents/issue-tracker.md#local-handoffs).

## Sources and licenses

[MIT](LICENSE). The window's program contains the typeface Nunito, under the [SIL Open Font License](art/fonts/Nunito-OFL.txt). The core and all six modules come from [principles-for-repos, revision 2026-11-28.1](https://github.com/joeloverbeck/principles-for-repos/tree/d46a230a7b0da7519df20d6c8b56e4942c4be2ca/docs/principles). The [engineering and productivity skills](https://github.com/mattpocock/skills/tree/688f28b1fffc493a91d0d92f4a41ec1a8a853194/skills) are Matt Pocock's, under [their MIT license](LICENSE-mattpocock-skills). They are vendored in `.claude/skills` and visible through `.agents/skills`, with Poker's links, invocation settings and choice of model for sub-agents, and one addition each in `to-spec` and `implement-spec`. Upstream's `retro` is left out. Repository setup, `prototype` and `wizard` require explicit invocation.
