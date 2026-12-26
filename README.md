# Poker Unfolded

Welcome to **The Side Pot**, a private poker club for adventurers between jobs. Sit down to no-limit Texas Hold’em with three people who have their own reasons to win, and a long memory for how they lost. Follow your best five cards as the board changes. Decide for yourself whether the woman who just bet her saddle money is bluffing.

**You can play a staged hand to its end.** This public repository holds the foundations of the intended Ubuntu desktop game, its accepted cash-game rules, the game that applies them, and a first [window](#the-window) at the illustrated table. The window plays one prepared hand, along any legal line, through the river or until everyone else folds. The game is a Rust library with no screen. It runs a whole evening, shuffling a deck for each hand or dealing cards you have chosen. Between hands the button and the blinds move on, and members top up, rebuy or leave. It can also explain a hand from one member’s view alone. A second program, for trying an evening and its pace, opens [the club's hall](#an-evening-with-scripted-members), where you introduce yourself, and then plays shuffled hand after shuffled hand with members who follow a script. Live opponents and runtime setup are future work. The owner selects the next work through [GitHub Issues](https://github.com/joeloverbeck/poker-unfolded/issues).

## Where decisions live

- [The club](docs/foundation/club.md) covers the experience, fictional stakes and how the owner will judge it.
- [Reading a hand](docs/foundation/play.md) walks through a hand where your nine stops counting. It sets the limits of the help.
- [Cash-game rules and worked hand](docs/rules/verification.md) provides the accepted rules, staged reading and verification.
- [People at the table](docs/foundation/people.md) covers introductions, character play, conversation, knowledge and returning to the club.
- [Engineering](docs/foundation/engineering.md) covers shared code and tooling, evidence, and the order in which changes land.
- [Art direction](art/README.md) governs studies, editable sources and the owner's choice before a spec or ticket.
- [Root instructions](CLAUDE.md) route contributors to the relevant decisions and the [constitution](docs/principles/principles-for-repos.md).

## The game

`src/` is the game and `tests/game/` tests it. Nothing else in the program decides by the rules, and one public type, `Evening`, is the way in. From one member's view of a hand, `Help` works out what they can be told about their cards, choices and costs. `cargo doc --open` describes both, and `cargo run --example staged_hand` prints what help says at each stage of the [staged hand](docs/rules/first-hand.md) to the member at seat A. The tests in `tests/game/` use only that public interface. An expected value cites the [answer key](docs/rules/worked-answers.md), or is labelled as derived by hand from the [rules](docs/rules/house-rules.md). Three kinds of test are exceptions. Two checks compare what `Help` lists with the game's own showdowns and best fives, so they show only that the two agree. Tests that replay a hand or play whole evenings at random check only what the rules keep true whatever happens. The tests of a live deal take the shuffled deck from the pinned package, the only source for it. `cargo test --release --test game larger_sweep -- --ignored --nocapture` plays 100,000 more random evenings in six minutes or more.

`tests/second_reading/` is a second program for the rules. The first version's reviewer wrote it from the [rules](docs/rules/house-rules.md). It plays random evenings beside the game and compares the blinds, turns, costs, sizes, settled pots and awards, and on random boards which holdings and cards `Help` lists. Its [documentation](tests/second_reading/main.rs) says what it leaves out and where each part comes from. Agreement shows that two readings of the rules match, so the answer key still decides what is right. `cargo test --release --test second_reading -- --ignored --nocapture` runs it in seconds, and it runs only on request.

The shuffle is `unfolded-random` from the family's [shared repository](https://github.com/joeloverbeck/unfolded-tabletop), the only dependency that the game itself is built from, pinned in `Cargo.toml` at one full revision. Whoever starts a live hand brings its seed, and can keep the number to replay the hand. The game keeps no seed and shows none. The generator is not cryptographic. The documentation of `Seed` says what that means for concealed cards.

## The window

`window/` opens the table of [art direction G](art/rounds/01-table/README.md) on an Ubuntu desktop with X11 or XWayland and a Vulkan driver. You sit at seat A of the [staged hand](docs/rules/first-hand.md), with Bram, Calla and Dorn. Build it in the checkout and put it in a place of its own, then start it from any folder:

```sh
cargo build --locked --release --package poker-window --bin poker-window
install -D target/release/poker-window target/play/poker-window
target/play/poker-window
```

`target/play/` holds the program that the owner starts, and only the second command writes there. The tests, `scripts/check-window` and a planted fault all build over `target/release/poker-window`.

The program holds its pictures and its typeface, and needs no other checkout, editor, client or account. It fills the screen. F11 changes to a window with a title bar and back. **Continue** shows one public event at a time and never answers for you. At your decision, fold, check, call, or choose an amount and bet or raise. Setting an amount only shows what it would cost. A press that the rules do not allow, or that comes out of turn or twice, places nothing, and the line above the buttons says why. The table shows each member's chips in this round and in the whole hand, the pots, any chips that go back, the cards shown at the end, the awards and the closing stacks. **Help** explains your cards, the order of hands and your choices, with who would still decide after each. On the flop and the turn it gives one example at a time of what the next card could do, and of each holding that already beats your cards. On the river it gives those holdings alone, until the cards are shown. Its left column scrolls when it holds more than it shows, and a scrollbar beside it shows how far. **Look back**, at the top right, shows the hand as you saw it at an earlier moment, read-only, Help included, and its arrows step to earlier and later moments. **Back to now** returns to the live moment with what you typed, the waiting sentence and where you were reading. **Leave after this hand** says that you will go once the hand is over, and a second press takes it back. Once it is over, **Play again** deals the same hand afresh, and **Leave** closes the window. Nothing is saved: opening the window again deals the same hand afresh.

The hand is labelled as staged because its cards are chosen and the others' answers are prepared. `staged-hand/` holds both. A prepared answer sees only what its member may know, and the game judges it like yours. An answer is prepared for every decision that Bram, Calla or Dorn can reach. If one were missing or illegal, play would stop and say so, and nobody would be folded or checked for them.

Bram, Calla and Dorn also have a few prepared lines, said on events everyone saw, so they tell you nothing the table does not show. One sentence waits at a time beside its speaker. **Next** or a fresh press of **Space** reads it into Table Talk, where everything said stays to be read again. Both do this only while Help is shut and the table is neither paused nor looked back at, and Space only while no field has the keyboard. A held key reads one sentence, and Space never places, sends or continues anything. Typing in the reply field and pressing Enter puts your words in Table Talk, and nobody acts on them. A reply or a legal action answers the waiting sentence, and the rest of that speech goes to Table Talk. A refused press leaves it waiting, and you can finish the hand without reading a line. **Pause** stops everything until **Resume**, and keeps what you have set, typed and are reading.

When the window is slow, several presses can reach it in one frame. It takes them in the order they came, one click or one run of typed keys to a frame, so each meets what the one before it left on show. `window/src/arrivals.rs` does this, and says why Enter and Space can go with the click before them. A fast test, `window/src/pairs.rs`, makes pairs of presses in one frame and one at a time, from seven starts with the controls on show and six keys, and names each difference that is meant.

`window/` depends on the game, `running-evening/`, `staged-hand/`, `words/` and `files/`. The game depends on no other package here. The window draws the game's public views and submits your actions. It decides nothing by the rules. The sentences that tell you the game's facts are made in `words/`, a package that needs no screen, so `scripts/check` tests them. Words written in `window/` itself, such as those of the action area, are tested only by `scripts/check-window`.

### An evening with scripted members

`scripted-evening/` is a program of its own. It opens the club's hall, and plays shuffled hands one after another once everybody has sat down. Bram, Calla and Dorn act by themselves, each after 4 to 14 seconds. They follow the script in `scripted-members/`, so the window says that they are scripted, and how well they play means nothing. What they say was written for that script and is nobody's own voice. The program that you start above cannot reach them, and `scripts/check` keeps it so. Start it from the checkout:

```sh
cargo run --locked --release --package scripted-evening
```

The hall follows [direction M](art/rounds/02-evening/README.md#what-the-selection-settles). A sheet lists you and the three members and opens one page at a time, yours first. There you write the name that the others call you by, of at most 24 characters, and an introduction of at most 600: how you look, and what they would know of you. They get exactly these words. Nothing is filled in but what you wrote here before. Without a name you cannot sit down, and the page says so. The introduction can stay empty. A member's page has their portrait, their seat, who plays them and their own introduction. **What leaves this computer** stands on every page. Here it says that nothing does.

Each member is on the way, here, or unable to come. Whoever has not arrived two minutes after the call is unable to come, and so is whoever is refused, at once. Their page says why and what you can do, and **Call again** makes one more attempt. Bram and Calla are here at once, and Dorn comes after 20 seconds. You can say how each of them comes: `now`, `late`, `again`, which is only when called again, or `never`:

```sh
cargo run --locked --release --package scripted-evening -- --calla again --dorn never
```

**Sit down** fixes your introduction for the evening. Before that nobody is asked anything. You need not wait for the last member: you then sit at the table with nothing dealt, and each takes their seat as they come and may say something. Whoever takes a seat gets the introductions of all four. The first hand is dealt once all three sit there and you have read every line. If somebody cannot come, call them again from the table, or leave. If somebody falls silent while taking their seat, the table says so, and you can wait or leave. **Practice hand** opens the staged hand, and **Back to the hall** returns from it. **Not tonight**, or closing the window in the hall, ends the program without a question. One evening is on at a time: a second window says so and offers only the practice hand, until the first evening has ended or its program has.

Once the hands begin, you press nothing to see what the others do. Each action stays on show for at least a second, and new cards and each pot that is won for two. Help, **Look back** and **Pause** hold the evening where it is: what comes meanwhile waits until you are back. The mark **Deciding** stands by whoever has to act, and on the sheet between hands by whoever is asked to buy in again. **Thinking** stands by whoever looks for something to say. At the table a member who has folded or is all-in keeps that mark, and the line beside **Table Talk** says who thinks. After two minutes without an answer, or three refused answers in a row, the mark of whoever has to act or buy in reads **Dozed off**. Nobody acts or buys in for them, and an answer that still comes counts. Play goes on without the words of whoever only looked for something to say. At the end of a hand the winner is named above the board, the cards that won the last pot have gold edges, and why each pot went where it did stays to be read. Two seconds later **Continue** leads to the sheet between hands. No hand is saved.

The sheet shows the table as a picture, how the hand came out, and for each person their chips, what this hand and the whole evening changed for them, and what they do now. **Top up** brings your chips back to 200, and with none left you can **Buy in again for 200**. Neither changes what you have won or lost tonight. The members say with an answer whether they stay, top up or go home after the hand, and only one without chips is asked. **Deal** is all that has to be pressed. While somebody still decides, it holds the next hand and says for whom, and a second press takes it back. The picture opens the table as the hand left it, and **Back** returns to where you were reading. **Pause** holds everything here too, a deal that waits included. The place of whoever has gone home stays empty.

A member can say something as they act: one line of at most 200 characters, with the face they put on and whom they say it to. It comes on show beside them together with the action, one sentence at a time with a count, and play stops there until you have read it. **Next** or **Space** goes on to the next sentence, and from the last one to the game. A reply or a legal action of yours reads the whole line. A sentence that is longer than its balloon scrolls there, and on the sheet the whole line stands at once. Whoever is spoken to may answer, and after two more lines play goes on, unless you reply: that begins a new exchange. Say a name and that member may answer you. Without one it is whoever said the line on show, or else whoever has been silent longest. You can always act without waiting for an answer, and one that comes too late is never shown. A line that comes while you type is still to be read when you have sent your words. An email address, or a sign that the typeface does not have, cannot be said, and the window says why. **Table Talk** keeps everything said tonight and scrolls beside its scrollbar. After a hand the sheet has the talk and the field instead, and the members say up to four lines, first the one whose chips changed most. **Deal** reads the line on show and waits for nobody who only looks for something to say. A line that was already on its way goes into Table Talk. Words change nothing in the game, and nothing checks whether they are true.

To leave before the first hand or between hands, or to close the window at any time after you sat down, ends the evening for everyone, so the window asks once. **Leave after this hand** asks nothing, and a second press takes it back. If you end the evening in the middle of a hand, that hand counts for nobody. The same sheet then shows what everybody bought in for, took away, and won or lost. It also comes when everybody else has gone home. A click within 0.4 seconds of such a change does nothing, because it was meant for what was there before.

`running-evening/` runs such an evening without a screen: whom to ask next, when each event is due, who may speak and how long the talk goes on, and what a late, repeated or illegal answer does. It also keeps what each member said they will do after the hand, a deal that waits, and what everybody bought in for and took away. It asks for every answer through one contract for a seat, `Seats`, and hands over only what that member may know. It takes the time from its caller, so its tests never wait. The window sleeps until the next event is due, and draws nothing in between.

#### Your introduction on this computer

`files/` keeps your name and your introduction in one text file, `introduction.txt`, for the next time. It lies in the folder `poker-unfolded` of your data folder, which is `$XDG_DATA_HOME`, or `~/.local/share` where that is not set. Only you can read it. It is replaced as a whole when you sit down, go to the practice hand, or leave the hall, if you have changed anything. The one before stays beside it as `introduction.txt.previous`. If the file cannot be read or written, your page says why, and what you typed stays there. Two empty files lie there too: `introduction.txt.lock`, and `evening.lock`, which the program of an evening holds while it is on.

To remove both introductions, close the hall and run this:

```sh
rm -f -- "${XDG_DATA_HOME:-$HOME/.local/share}"/poker-unfolded/introduction.txt{,.previous}
```

### Checking the window

`scripts/check-window` lints and tests `window/` and `scripted-evening/`. With `--fast` it stops there and opens no window. Besides the tools below it needs Xvfb and xdotool, and it leaves your own screen alone. It plays the real window with a real mouse and keyboard in many short journeys, each on a display of its own:

- What a player can do, at 3072 × 1728 and at 6144 × 3456 with scale 2. `window/tests/native/main.rs` lists these journeys. They also compare the table and Help with the chosen stills. Up to 4% of an area may differ, and a few changed words in Help's order of hands are far less than that. So after a change of words, look at the picture as well. Three of them play the time between hands: they top up, buy in again, take back a deal that waits, pause, return to the table, and end the evening by closing the window or by itself. Two journeys of an evening end it with **Leave**. Three more talk: they read lines sentence by sentence, reply, play through a line, type while one arrives, and deal during the talk. And three begin in the hall. They write an introduction and sit down before everybody has come, call again a member who was turned away, practise and go home, and scroll long words with the wheel and the bar. They compare the hall with its chosen stills too.
- Short cases, stops at a missing or illegal answer, and dangers of the next card, at the smaller size only.
- Presses that reach the window in one frame, such as a click on More and then one on Bet, or Enter in the reply field and a click, also at the smaller size only. They must count one after another, and no spoken line may be lost that would not be lost one at a time. The test names the one pair that it leaves out.
- Evenings that go on by themselves: four hands with the button at every seat, a member who dozes off and wakes, and the scripted evening from the hall to the table, at the smaller size only. While nothing is due, the window must draw nothing.
- A member who has not come after two minutes, and a second window beside an evening whose program is then killed, also at the smaller size only.
- Deals that differ only in cards you cannot see, also at the smaller size only. They are walked through every moment and every example in Help, and then looked back at, and must look the same until the game discloses what differs.

Most journeys of an evening go by a clock that the test moves. It stands still until the test writes the next time to the window's program, and the window's report says which time it shows and when the evening goes on by itself next. So the test goes from one event to the next, and however late a picture comes, what the test looks for is still there. Three journeys go by the machine's clock, because only that shows what they are for: `a_member_dozes_off_and_wakes`, that the window sleeps and wakes by itself, `the_worked_hand_plays_by_itself`, that a whole hand goes on alone, and `the_scripted_evening_says_what_it_is`, that the scripted program does. The programs that a player starts always go by the machine's clock, and have no option to change that.

Whatever is not the staged hand from its start is on a table of a second program, `other-tables`, that only the test opens, except for the scripted evening. That display has no window manager, so the full screen itself and F11 are not tested, and whether the table reads well is the owner's to judge.

Each window names its journey and the time that it took as it closes. While you change the window, play only the journeys that the change touches, and run the whole check once at the end, after the review. This plays one, and its last word is any part of a test's name:

```sh
cargo test --locked --release --package poker-window --test native -- --ignored at_the_stills_size::calling_brings_the_flop
```

You can name several. One that fits no test is passed over without a word and the run still says "ok", so compare how many tests ran with how many you named.

The test starts the window with `--report`. Started that way, the window ends at once if two of its systems use the same thing and nothing says which of them comes first, because Bevy would then pick one. So every journey then fails within seconds, and prints what Bevy found. The tests that open no window look for the same, except in the part of the program that draws. Bevy leaves out the names of the two unless it is built with its `debug` feature. This shows them, after a build of about a minute and a half:

```sh
cargo test --locked --release --package poker-window --features bevy/debug --test native -- --ignored at_the_stills_size::calling_brings_the_flop
```

The window stops at the first schedule that has such a pair, so another can show once the first is put right. The window that the owner starts checks nothing of this kind.

The whole check plays both sizes even if one fails, and names at the end what failed at each. It plays six journeys at a time, and at the owner's size three, which stays inside 6 GB. On the graphics card each window at the owner's size takes about 2,230 MiB while it opens and then 1,560, as `nvidia-smi` counts it, so other games' windows on the same card can leave too little. The check reads how much is free just before it opens the first of these windows, and plays two or one at a time when there is no room for three. `POKER_WINDOW_JOURNEYS=N` and `POKER_WINDOW_OWNERS_JOURNEYS=N` set other numbers, and `POKER_WINDOW_CAPTURES=FOLDER` keeps a picture of each step. One native run plays on the machine at a time. A second one waits for it and says so.

Other work on the machine slows a run and should not fail it. Only `a_member_dozes_off_and_wakes` has times that a very busy machine can use up: the test has to see the window sleep for ten of the 40 seconds that Calla dozes, and then her answer less than 38 seconds after it took the keyboard away. The answer is due within 30 of them, and a wait that wrongly began afresh would take 40. After each click, turn of the wheel and typed text, the test waits until the window reports that it has handled it and drawn what followed. The window also counts the pictures that it hands over, and the test counts those that reach its display whole, so it reads the pixels once the right picture is there. If that takes more than 90 seconds, the journey fails and gives both counts. A session whose memory scope is full can hold a window up that long, as if nothing woke it. The whole check says at its end how often its scope was held back at its limit, which can happen more than a thousand times in a run that passes too. If a journey failed so, run the check in a scope of its own: `systemd-run --user --scope --collect -q -p MemoryHigh=6G -p MemoryMax=8G -p MemorySwapMax=1G -- scripts/check-window`. If the window's program ends first, the journey fails at once and prints how it ended. When that was because no memory was left to draw in, play that journey again by itself with the first command above, and look at `nvidia-smi` meanwhile. If it passes, and its window takes no more of the card than said above, its failure does not count against the whole check. If it fails again, first see what else fills the card, and then look for the cause in the window. After a change to how the test waits, play a few journeys on a machine made busy. This holds them to two processors' worth of time, handed out once a second, so that everything stops for part of each second. Build the test first with the first command above:

```sh
systemd-run --user --scope --collect -q --unit=busy-window -p CPUQuota=200% -p CPUQuotaPeriodSec=1s \
    -p MemoryMax=6G -p MemorySwapMax=0 -p OOMPolicy=continue -- timeout 600 \
    cargo test --locked --release --package poker-window --test native -- --ignored --test-threads=4 at_the_stills_size::
```

To end that run early, stop it with its windows by `systemctl --user stop busy-window.scope`. Killing the test alone leaves them open.

Bevy is pinned at the family's version, with the `wgpu-hal` that the family patches for it. `tests/shared_tools.rs` checks both in `Cargo.lock`, and that every manifest names the same revision of the shared repository. To take the window's adoption back, remove `window/`, its workspace member, the `[patch.crates-io]` entry and that test together.

## Checking a fresh checkout

Run `scripts/check` on Ubuntu with Bash, Git, jq, ShellCheck, unzip, [rustup](https://rustup.rs) and [Lychee](https://github.com/lycheeverse/lychee) 0.24.2. `rust-toolchain.toml` pins Rust 1.100.0, which `rustup toolchain install` installs in this directory. To install the link checker with Cargo, run `cargo install lychee --locked --version 0.24.2`. Then run `cargo fetch --locked` once, with a network connection, to get the shared packages at the revision that `Cargo.lock` names, and the crates.io packages that the development tools and the window need. Run `scripts/test-check` to exercise, in a disposable checkout, disabled editors, command and permission drift, personal paths, changed typefaces, changed rule files, a game that depends on a client of its own, a window that holds the scripted members, window's sentences, scripted members, a staged hand or files of the owner that need Bevy, a dependency list that cargo tree cannot make, ShellCheck script defects, an unformatted game and a sentence that no test holds. It says how long each took. It also needs zip. GitHub Actions runs both commands, side by side, on pull requests and pushes to main.

These two, `scripts/check-window` and `scripts/plant-faults` begin by saying which commit they run on, in which folder and with how many changed files. They end by saying whether they passed and how long they took. A log with the first line and without the last is of a run that still goes on or was killed outright.

The check runs offline once those tools are installed and those packages are fetched. It formats everything, and lints and tests the game, the running evening, the scripted members, the staged hand, the window's sentences in `words/` and the owner's files in `files/` with the locked dependencies, each by itself. It fails if any of them is built or tested from anything that draws, opens a window or runs a client. It also fails when a branch adds a sentence for the owner that stands whole in no test, or takes away the test that held one, and names the sentence. It does not build or test `window/` or `scripted-evening/`, and says so at the end: the window's build does not fit in the hosted job's five minutes, so run `scripts/check-window` after a change to the window or to what it uses. It fails when an accepted rule file differs from the SHA-256 it records, until the game and its tests are brought into line with the change. `cargo test --locked --test quotations` helps with that: it lists the comments that name the document and quote what changed. With `-- --ignored` at its end it asks GitHub instead, and lists the comments that quote an issue or a pull request wrongly. It verifies Git integrity, instruction and skill links, required foundations, cash-game rules and constitutional files, the four art server registrations, ShellCheck cleanliness under `scripts/`, local Markdown links and whitespace. It searches every tracked or new file, the contents of zip archives and the targets of symbolic links, and refuses a personal path or a file link. It also refuses a study typeface or licence text that differs from `art/fonts/SHA256SUMS`. Keep the Codex art blocks in JSON order, with one line each for the command and arguments. The language check catches common source extensions and script interpreters. Review embedded code and unusual formats against the [language policy](docs/foundation/engineering.md).

[Art setup](art/README.md) is only needed for visual work. Future play will need the owner's own signed-in clients. Keep their credentials, play profiles, conversations and saves outside this public checkout.

For an unfinished interview or a pending spec, see [local handoffs](docs/agents/issue-tracker.md#local-handoffs).

## Planting a fault

To show that a test fails when what it guards is broken, plant the fault with the family's `plant-fault`, which the example of that name runs at the pinned revision:

```sh
systemd-run --user --scope --collect -q -p MemoryMax=6G -p MemorySwapMax=0 -p OOMPolicy=continue -- \
    bwrap --dev-bind / / --tmpfs /tmp -- \
    cargo run --locked --quiet --example plant-fault -- --require-failed-test --edit src/help.rs 'OLD TEXT' 'FAULT' -- timeout 300 cargo test --locked
```

Bubblewrap (`bwrap`) gives the run a `/tmp` of its own, because a fault can delete what a wrong path names. So the checkout, its build folder and the receipts have to lie outside the real `/tmp`. Until the fault is out again, the original of the file lies in `TMPDIR`. Where that is not set, it lies in the run's own `/tmp` and goes with the run. So commit first: after a run that was killed, only Git may still have it.

The command runs the tests on the unchanged code, which must pass, puts the fault in, runs them again, names the tests that fail and the first panic, and puts the file back. It exits 0 when the tests fail with the fault in and name a failed test, 1 when they still pass, and 2 with no verdict, as when the faulted code does not build or its tests run away; `--help` gives the rest. With `--receipt PATH`, a new path for each fault, it keeps the verdict there and the two runs' output in `PATH.first.log` and `PATH.log`, for whoever reviews the change. When the fault only adds to the old text, `--edit` refuses it, because the old text would still be there. Use `--edit-line FILE 'WHOLE LINE' 'FAULTY LINE'` then. Read the failure it names: a fault is caught only by the assertion that was meant to catch it.

To plant several faults for one check, name each with `--fault` and give its edits after the name:

```sh
systemd-run --user --scope --collect -q -p MemoryMax=6G -p MemorySwapMax=0 -p OOMPolicy=continue -- \
    bwrap --dev-bind / / --tmpfs /tmp -- \
    cargo run --locked --quiet --example plant-fault -- --require-failed-test --receipt target/faults/help \
    --fault 'first name' --edit src/help.rs 'OLD TEXT' 'FAULT' \
    --fault 'second name' --edit-line words/src/hand.rs 'WHOLE LINE' 'FAULTY LINE' \
    -- timeout 300 cargo test --locked
```

The tests run once on the unchanged code and once for each fault, which is planted by itself. A fault that is missed does not stop the others. The last lines give each fault's outcome with the first test that failed, and the command exits 0 only when every fault is caught, or missed as marked. `--expect-missed` and a name mark a fault that these tests are known not to see. With `--fault`, `--receipt` names a folder that must not exist yet, and puts a receipt and a log for each fault there. Faults that need different tests need a run for each command.

The faults that the tests of an evening are known to catch stand in `scripts/plant-faults`, in lists. Its head says what each is for and when to run it, for example with `scripts/plant-faults evening`. Add a fault only when the game would still look right with it, as with a card that leaks or an event that comes too soon.

Plant the fault in what is reported or shown, such as `src/help.rs` or `words/src/`. In what moves a hand on, such as `src/facts.rs` or `src/hand.rs`, it can leave the hand without an end, and the tests then loop and fill the memory. The scope and the `timeout` end such a run by themselves, and the file is still put back. If the probe itself was killed, the fault is still in the file: look with `git status` and put it back before anything else.

For a fault that only a native journey can catch, edit the file under `window/src/` or `words/src/` and give it the command that plays that one journey, from [The window](#the-window). It plays the journey once on the unchanged code and once for each fault.

## Sources and licenses

[MIT](LICENSE). The window's program contains the typeface Nunito, under the [SIL Open Font License](art/fonts/Nunito-OFL.txt). The core and all six modules come from [principles-for-repos, revision 2026-11-28.1](https://github.com/joeloverbeck/principles-for-repos/tree/d46a230a7b0da7519df20d6c8b56e4942c4be2ca/docs/principles). The [engineering and productivity skills](https://github.com/mattpocock/skills/tree/6634aff3416b6cd9cc6ac825ab68349096ff35eb/skills) are Matt Pocock's, under [their MIT license](LICENSE-mattpocock-skills). They are vendored in `.claude/skills` and visible through `.agents/skills`, with local invocation settings for Poker. Repository setup, `prototype` and `wizard` require explicit invocation.
