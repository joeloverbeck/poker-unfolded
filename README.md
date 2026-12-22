# Poker Unfolded

Welcome to **The Side Pot**, a private poker club for adventurers between jobs. Sit down to no-limit Texas Hold’em with three people who have their own reasons to win, and a long memory for how they lost. Follow your best five cards as the board changes. Decide for yourself whether the woman who just bet her saddle money is bluffing.

**You can play a staged hand to its end.** This public repository holds the foundations of the intended Ubuntu desktop game, its accepted cash-game rules, the game that applies them, and a first [window](#the-window) at the illustrated table. The window plays one prepared hand, along any legal line, through the river or until everyone else folds. The game is a Rust library with no screen. It runs a whole evening, shuffling a deck for each hand or dealing cards you have chosen. Between hands the button and the blinds move on, and members top up, rebuy or leave. It can also explain a hand from one member’s view alone. Further hands, live hands, live opponents and runtime setup are future work. The owner selects the next work through [GitHub Issues](https://github.com/joeloverbeck/poker-unfolded/issues).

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

`window/` opens the table of [art direction G](art/rounds/01-table/README.md) on an Ubuntu desktop with X11 or XWayland and a Vulkan driver. You sit at seat A of the [staged hand](docs/rules/first-hand.md), with Bram, Calla and Dorn. Build it in the checkout, then start it from any folder:

```sh
cargo build --locked --release --package poker-window --bin poker-window
target/release/poker-window
```

The program holds its pictures and its typeface, and needs no other checkout, editor, client or account. It fills the screen. F11 changes to a window with a title bar and back. **Continue** shows one public event at a time and never answers for you. At your decision, fold, check, call, or choose an amount and bet or raise. Setting an amount only shows what it would cost. A press that the rules do not allow, or that comes out of turn or twice, places nothing, and the line above the buttons says why. The table shows each member's chips in this round and in the whole hand, the pots, any chips that go back, the cards shown at the end, the awards and the closing stacks. **Help** explains your cards, the order of hands and your choices. Nothing is saved: opening the window again deals the same hand afresh.

The hand is labelled as staged because its cards are chosen and the others' answers are prepared. `staged-hand/` holds both. A prepared answer sees only what its member may know, and the game judges it like yours. An answer is prepared for every decision that Bram, Calla or Dorn can reach. If one were missing or illegal, play would stop and say so, and nobody would be folded or checked for them.

Bram, Calla and Dorn also have a few prepared lines, said on events everyone saw, so they tell you nothing the table does not show. One sentence waits at a time beside its speaker. **Next** or a fresh press of **Space** reads it into Table Talk, where everything said stays to be read again. Space does this only while no field has the keyboard and Help is shut. A held key reads one sentence, and Space never places, sends or continues anything. Typing in the reply field and pressing Enter puts your words in Table Talk, and nobody acts on them. A reply or a legal action answers the waiting sentence, and the rest of that speech goes to Table Talk. A refused press leaves it waiting, and you can finish the hand without reading a line. **Pause** stops everything until **Resume**, and keeps what you have set, typed and are reading. The still's Leave control is left out until it does something.

`window/` depends on the game, and the game on neither package. The window draws the game's public views and submits your actions. It decides nothing by the rules.

`scripts/check-window` lints and tests it. Besides the tools below it needs Xvfb and xdotool, and it leaves your own screen alone. It plays the real window with a real mouse and keyboard in many short journeys, each on a display of its own: four at a time, and then those at the owner's size two at a time, so that a run stays well inside 6 GB (`POKER_WINDOW_JOURNEYS=N` and `POKER_WINDOW_OWNERS_JOURNEYS=N` set other numbers). The journeys that a player can take run at 3072 × 1728 and at 6144 × 3456 with scale 2: the worked line to the awards, a fold, wins by folds, a call for the whole stack, refused input, the chosen still's decision, and the talk with Space held, modified, composed and typed, focus lost and regained, Help, a pause, a reply and actions while a sentence waits. Short cases, stops at a missing or illegal answer, and deals that differ only in cards you cannot see run at the smaller size, from a second program, `other-staged-hands`, that only the test opens. The test compares the table and Help with the chosen stills, and says which sizes ran and what drew them. It takes several minutes. `POKER_WINDOW_CAPTURES=FOLDER scripts/check-window` keeps a picture of each step. That display has no window manager, so the full screen itself and F11 are not tested, and whether the table reads well is the owner's to judge.

Bevy is pinned at the family's version, with the `wgpu-hal` that the family patches for it. `tests/shared_tools.rs` checks both in `Cargo.lock`, and that every manifest names the same revision of the shared repository. To take the window's adoption back, remove `window/`, its workspace member, the `[patch.crates-io]` entry and that test together.

## Checking a fresh checkout

Run `scripts/check` on Ubuntu with Bash, Git, jq, ShellCheck, unzip, [rustup](https://rustup.rs) and [Lychee](https://github.com/lycheeverse/lychee) 0.24.2. `rust-toolchain.toml` pins Rust 1.100.0, which `rustup toolchain install` installs in this directory. To install the link checker with Cargo, run `cargo install lychee --locked --version 0.24.2`. Then run `cargo fetch --locked` once, with a network connection, to get the shared packages at the revision that `Cargo.lock` names, and the crates.io packages that the development tools and the window need. Run `scripts/test-check` to exercise disabled editors, command and permission drift, personal paths, changed typefaces, changed rule files, ShellCheck script defects and an unformatted game in a disposable checkout. It also needs zip. GitHub Actions runs both commands on pull requests and pushes to main.

The check runs offline once those tools are installed and those packages are fetched. It formats everything, and lints and tests the game and the staged hand with the locked dependencies, each by itself. It fails if either is built from anything that draws, opens a window or runs a client. It does not build or test the window, and says so at the end: the window's build does not fit in the hosted job's five minutes, so run `scripts/check-window` after a change to the window or to what it uses. It fails when an accepted rule file differs from the SHA-256 it records, until the game and its tests are brought into line with the change. It verifies Git integrity, instruction and skill links, required foundations, cash-game rules and constitutional files, the four art server registrations, ShellCheck cleanliness under `scripts/`, local Markdown links and whitespace. It searches every tracked or new file, the contents of zip archives and the targets of symbolic links, and refuses a personal path or a file link. It also refuses a study typeface or licence text that differs from `art/fonts/SHA256SUMS`. Keep the Codex art blocks in JSON order, with one line each for the command and arguments. The language check catches common source extensions and script interpreters. Review embedded code and unusual formats against the [language policy](docs/foundation/engineering.md).

To show that a test fails when what it guards is broken, plant the fault with the family's `plant-fault`, which the example of that name runs at the pinned revision:

```sh
cargo run --locked --quiet --example plant-fault -- --require-failed-test --edit src/facts.rs 'OLD TEXT' 'FAULT' -- cargo test --locked
```

It runs the tests on the unchanged code, which must pass, puts the fault in, runs them again, names the tests that fail and the first panic, and puts the file back. It exits 0 when the tests fail with the fault in and name a failed test, 1 when they still pass, and 2 with no verdict, as when the faulted code does not build; `--help` gives the rest. Read the failure it names: a fault is caught only by the assertion that was meant to catch it.

[Art setup](art/README.md) is only needed for visual work. Future play will need the owner's own signed-in clients. Keep their credentials, play profiles, conversations and saves outside this public checkout.

For an unfinished interview or a pending spec, see [local handoffs](docs/agents/issue-tracker.md#local-handoffs).

## Sources and licenses

[MIT](LICENSE). The window's program contains the typeface Nunito, under the [SIL Open Font License](art/fonts/Nunito-OFL.txt). The core and all six modules come from [principles-for-repos, revision 2026-11-28.1](https://github.com/joeloverbeck/principles-for-repos/tree/d46a230a7b0da7519df20d6c8b56e4942c4be2ca/docs/principles). The [engineering and productivity skills](https://github.com/mattpocock/skills/tree/6634aff3416b6cd9cc6ac825ab68349096ff35eb/skills) are Matt Pocock's, under [their MIT license](LICENSE-mattpocock-skills). They are vendored in `.claude/skills` and visible through `.agents/skills`, with local invocation settings for Poker. Repository setup, `prototype` and `wizard` require explicit invocation.
