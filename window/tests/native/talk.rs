//! Talk at the table, ticket #39 and `docs/foundation/people.md`, "Talk at reading speed": one
//! waiting sentence beside its speaker, read with Next or a fresh press of Space, and a reply in
//! the owner's own words. Nothing said, read or typed moves a chip, and no action waits for the
//! talk. Each step checks what stays on show as well as what changes.

use std::time::Duration;

use super::desk::Input::{self, Click, Tap, Type};
use super::desk::{Desk, STILLS, Screen};
use super::{chosen, expect_like, go_on, place, to_the_flop};

/// The speakers' faces in the still, which no balloon covers and nothing that is said changes.
/// Each member has one drawn face, so their expression is the same for every line.
const FACES: [(&str, Rectangle); 3] = [
    ("Bram's face", (180.0, 330.0, 380.0, 420.0)),
    ("Calla's face", (1400.0, 260.0, 260.0, 300.0)),
    ("Dorn's face", (2500.0, 420.0, 380.0, 400.0)),
];

/// A rectangle of the still: left, top, width and height.
type Rectangle = (f32, f32, f32, f32);

/// Longer than the keyboard takes to start repeating a held key.
const HELD: Duration = Duration::from_millis(1500);

fn faces_as_they_were(now: &Screen, before: &Screen) {
    for (face, (x, y, width, height)) in FACES {
        let area = now.still(x, y, width, height);
        assert_eq!(now.changed(before, area), 0.0, "{face} is as it was");
    }
}

/// Fails unless the balloon on show has each of `parts`.
fn waiting(screen: &Screen, parts: &[&str]) {
    let said = screen.words_in("balloon");
    for part in parts {
        assert!(
            said.contains(part),
            "{part:?} is not in the balloon: {said:?}"
        );
    }
}

fn in_table_talk(screen: &Screen, line: &str) {
    let talk = screen.words_in("table talk");
    assert!(
        talk.contains(line),
        "{line:?} is not in Table Talk: {talk:?}"
    );
}

/// Fails unless the window still shows `screen` once a moment has passed.
fn unchanged(desk: &mut Desk, screen: &Screen, why: &str) {
    std::thread::sleep(Duration::from_millis(300));
    assert!(desk.look().frame == screen.frame, "{why}");
}

/// The still's moment: Bram's and Calla's lines read, and Dorn's first sentence waiting at 88.
/// Then a refusal, Help, a pause, the long sentence, a call, a duplicate and the turn.
pub fn dorn_speaks_while_you_decide_at_88(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    flop.expect("Nobody has spoken yet.");
    assert_eq!(flop.control("balloon"), None, "nobody has spoken");
    let bet = place(desk, &flop, "bet", "20");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    waiting(
        &raised,
        &["Bram", "All of it, then.", "1 of 1", "Space", "Next"],
    );
    faces_as_they_were(&raised, &bet);
    desk.keep(&raised, "bram-speaks");

    // A click on Next reads the sentence into Table Talk, and nothing else.
    let read = desk.press(&raised, "next");
    assert_eq!(read.control("balloon"), None, "one sentence is read");
    in_table_talk(&read, "Bram All of it, then.");
    let so_far = raised.area_of("so far");
    assert_eq!(read.changed(&raised, so_far), 0.0, "the history is apart");
    let called = go_on(desk, &read, "Calla calls 30.");
    waiting(&called, &["Calla", "I\u{2019}ll look.", "1 of 1"]);
    faces_as_they_were(&called, &bet);
    desk.keep(&called, "calla-speaks");
    desk.keys(&["space"]);
    let heard = desk.after(&called);
    assert_eq!(heard.control("balloon"), None, "Space reads one sentence");
    in_table_talk(&heard, "Bram All of it, then.");
    in_table_talk(&heard, "Calla I\u{2019}ll look.");

    let decision = go_on(desk, &heard, "Dorn folds.");
    decision.expect("Your decision");
    waiting(&decision, &["Dorn", "I threw away a six", "1 of 3 "]);
    faces_as_they_were(&decision, &bet);
    desk.keep(&decision, "dorn-speaks-at-88");
    let still = chosen("01-table/g-round-cleared");
    for (what, area) in [
        // Its lines are compared by their words above. Small type is softened differently.
        ("Table Talk's reply field", (1400.0, 1630.0, 620.0, 76.0)),
        ("Dorn's first sentence", (1800.0, 200.0, 640.0, 290.0)),
        ("Dorn at 88", (2480.0, 300.0, 560.0, 500.0)),
    ] {
        expect_like(&decision, &still, what, area);
    }

    // A refusal leaves the sentence where it is.
    let refused = desk.press(&decision, "closed raise");
    refused.expect("Not placed. A raise is not open here. Nothing changed.");
    for part in ["balloon", "table talk", "so far"] {
        let area = decision.area_of(part);
        assert_eq!(refused.changed(&decision, area), 0.0, "{part} is as it was");
    }
    desk.keep(&refused, "refused-while-dorn-speaks");

    // Space reads nothing under Help, and the sentence waits under it.
    let help = desk.press(&refused, "help");
    desk.keys(&["space"]);
    unchanged(desk, &help, "Space reads nothing under Help");
    let closed = desk.press(&help, "close help");
    assert!(closed.frame == refused.frame, "the table is as it was");

    // A pause freezes everything, and resuming finds it as it was.
    let paused = desk.press(&refused, "pause");
    paused.expect("Paused");
    desk.keys(&["space", "Return"]);
    desk.click(&refused, "call", 1);
    unchanged(desk, &paused, "nothing moves while paused");
    desk.keep(&paused, "paused");
    let resumed = desk.press(&paused, "resume");
    assert!(resumed.frame == refused.frame, "the table is as it was");

    // The long sentence fits the balloon, above its count, and no chip moves.
    desk.keys(&["space"]);
    let long = desk.after(&resumed);
    waiting(&long, &["Dorn", "grandmother", "2 of 3 "]);
    let (sentence, count) = (long.line("grandmother"), long.line("2 of 3"));
    assert!(
        sentence.y + sentence.height <= count.y,
        "the sentence ends above its count"
    );
    for part in ["fold", "call", "closed raise", "so far"] {
        let area = resumed.area_of(part);
        assert_eq!(long.changed(&resumed, area), 0.0, "{part} is as it was");
    }
    long.expect("88");
    desk.keep(&long, "a-long-sentence");

    // A legal action answers the waiting sentence, and the rest goes to Table Talk.
    let call = desk.press(&long, "call");
    call.expect("You call 10.").expect("168");
    assert_eq!(call.control("balloon"), None, "the call answers Dorn");
    in_table_talk(&call, "nowhere else to be");
    desk.keep(&call, "the-call-answers-dorn");
    // A sentence can be taller than the panel, so every line on show is read on the way up.
    let mut earlier = call;
    let mut read = String::new();
    while !read.contains("Bram All of it") {
        earlier = desk.wheel_up(&earlier, "table talk", 1);
        read.push_str(&earlier.words().join(" "));
        read.push_str(&earlier.words_in("table talk"));
    }
    for line in [
        "grandmother",
        "I threw away a six",
        "Calla I\u{2019}ll look.",
    ] {
        assert!(
            read.contains(line),
            "{line:?} is not in Table Talk: {read:?}"
        );
    }
    desk.keep(&earlier, "earlier-talk");

    // A second press of the call counts for nothing, and says so.
    let twice = desk.press(&earlier, "placed");
    twice.expect("Already placed. Your call").expect("168");
    let talk = earlier.area_of("table talk");
    assert_eq!(
        twice.changed(&earlier, talk),
        0.0,
        "Table Talk is as it was"
    );

    // On the turn Bram speaks while the owner sizes a bet. Space in the field types nothing.
    let turn = go_on(desk, &twice, "The turn: king of diamonds.");
    waiting(
        &turn,
        &["Bram", "Nothing left for me to do now but watch.", "1 of 1"],
    );
    let sized = desk.type_into(&turn, "amount", "80");
    desk.keys(&["space"]);
    unchanged(desk, &sized, "Space in the amount field reads nothing");
    assert_eq!(desk.look().words_in("amount"), "80");
    desk.keep(&sized, "bram-speaks-while-you-size-a-bet");
    let bet = desk.press(&sized, "bet");
    bet.expect("You bet 80.");
    assert_eq!(bet.control("balloon"), None, "the bet answers Bram");
    // Issue #88: Table Talk "keeps its place when a line arrives". The owner has scrolled it up.
    in_table_talk(&bet, "Bram All of it, then.");
    desk.keep(&bet, "the-bet-answers-bram");
    let end = desk.wheel(&bet, "table talk", true, 20);
    in_table_talk(&end, "Bram Nothing left for me to do now but watch.");
}

/// A fresh press of Space reads one sentence. One that is held, modified, composed or typed in
/// a field reads nothing, nor does a second one in the same frame, and a reply is text. On the
/// flop A checks, Calla bets 10, and Dorn folds and speaks while A can call or raise.
pub fn space_reads_one_sentence_a_press(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let checked = desk.press(&flop, "check");
    let bram = go_on(desk, &checked, "Bram checks.");
    let calla = go_on(desk, &bram, "Calla bets 10.");
    let decision = go_on(desk, &calla, "Dorn folds.");
    waiting(&decision, &["Dorn", "I threw away a six", "1 of 3 "]);

    let editing = desk.type_into(&decision, "amount", "30");
    desk.keys(&["space"]);
    unchanged(desk, &editing, "Space in the amount field reads nothing");
    desk.click(&editing, "so far", 1);
    let table = desk.after(&editing);
    waiting(&table, &["1 of 3 "]);
    desk.keys(&["shift+space"]);
    unchanged(desk, &table, "a modified Space reads nothing");
    desk.keys(&["dead_acute", "space"]);
    unchanged(desk, &table, "a composed Space reads nothing");

    // Space after a click on a control reads a sentence and leaves the control alone. A second
    // tap that comes in the same frame reads nothing: its sentence was not on show yet (#48).
    let more = desk.press(&table, "more");
    assert_eq!(more.words_in("amount"), "31");
    desk.held_up(&more, &[Tap("space"), Tap("space")]);
    let second = desk.after(&more);
    waiting(&second, &["grandmother", "2 of 3 "]);
    unchanged(desk, &second, "the sentence that came on show stays");
    assert_eq!(
        second.words_in("amount"),
        "31",
        "the control did not act again"
    );
    desk.keep(&second, "space-after-a-click");

    // A held Space reads one sentence, however long it is held.
    desk.hold("space");
    let third = desk.after(&second);
    waiting(&third, &["nowhere else to be", "3 of 3 "]);
    std::thread::sleep(HELD);
    unchanged(desk, &third, "a held Space reads one sentence");
    desk.release("space");
    unchanged(desk, &third, "letting go reads nothing");

    // Spaces in a reply are text, and so is what is composed there. Sending it answers Dorn.
    desk.click(&third, "reply", 1);
    let typing = desk.after(&third);
    desk.type_text("Well folded, My friend");
    desk.keys(&["dead_acute", "e"]);
    let typed = desk.after(&typing);
    let reply = typed.words_in("reply");
    assert!(reply.starts_with("Well folded, My friend"), "{reply:?}");
    waiting(&typed, &["nowhere else to be", "3 of 3 "]);
    desk.keep(&typed, "typing-a-reply");

    // A pause keeps the reply, the amount and the sentence. It takes the keyboard from the field.
    let paused = desk.press(&typed, "pause");
    desk.type_text("x");
    unchanged(desk, &paused, "nothing is typed while paused");
    let resumed = desk.press(&paused, "resume");
    assert_eq!(resumed.words_in("reply"), reply, "the reply is kept");
    assert_eq!(resumed.words_in("amount"), "31", "the amount is kept");
    waiting(&resumed, &["nowhere else to be", "3 of 3 "]);
    desk.keep(&resumed, "resumed-with-a-reply-typed");
    desk.click(&resumed, "reply", 1);
    let typed = desk.after(&resumed);
    desk.keys(&["Return"]);
    let sent = desk.after(&typed);
    assert_eq!(sent.control("balloon"), None, "the reply answers Dorn");
    in_table_talk(&sent, &format!("You {reply}"));
    let prompt = "Say something to the table\u{2026}";
    assert_eq!(sent.words_in("reply"), prompt, "the field is empty again");
    sent.expect("Calla bets 10.").expect("Your decision");
    desk.keep(&sent, "the-reply-answers-dorn");

    // With nothing waiting, Space does nothing at all.
    desk.click(&sent, "so far", 1);
    let quiet = desk.after(&sent);
    desk.keys(&["space"]);
    unchanged(desk, &quiet, "with no sentence Space does nothing");
    let call = desk.press(&quiet, "call");
    call.expect("You call 10.");
    in_table_talk(&call, &format!("You {reply}"));
}

/// Continue leaves a waiting sentence alone, and only the newest held speech follows it. A held
/// Space reads nothing across a change of focus or an overlay, and an action answers the talk.
pub fn focus_and_a_held_space_leave_the_sentence(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let bet = place(desk, &flop, "bet", "20");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    let called = go_on(desk, &raised, "Calla calls 30.");
    let balloon = raised.area_of("balloon");
    assert_eq!(
        called.changed(&raised, balloon),
        0.0,
        "Continue reads nothing"
    );
    let decision = go_on(desk, &called, "Dorn folds.");
    waiting(&decision, &["Bram", "All of it, then."]);
    desk.keep(&decision, "bram-still-waits-at-88");
    // A click on Next and a tap of Space in one frame read the one sentence that was on show.
    desk.held_up(&decision, &[Click("next"), Tap("space")]);
    let dorn = desk.after(&decision);
    waiting(&dorn, &["Dorn", "I threw away a six", "1 of 3 "]);
    in_table_talk(&dorn, "Bram All of it, then.");
    dorn.expect_no("I\u{2019}ll look.");

    // Held through a loss of focus and its return, Space reads only the one sentence.
    desk.hold("space");
    let second = desk.after(&dorn);
    waiting(&second, &["2 of 3 "]);
    desk.focus_away();
    std::thread::sleep(Duration::from_millis(500));
    desk.focus();
    std::thread::sleep(HELD);
    unchanged(desk, &second, "a Space held across focus reads nothing");
    desk.release("space");
    unchanged(desk, &second, "letting go reads nothing");
    desk.keep(&second, "after-focus-came-back");

    // Focus that goes and comes back with no key held leaves the next press fresh.
    desk.focus_away();
    desk.focus();
    desk.keys(&["space"]);
    let third = desk.after(&second);
    waiting(&third, &["3 of 3 "]);

    // Held across Help, Space reads nothing when Help closes.
    let help = desk.press(&third, "help");
    desk.hold("space");
    std::thread::sleep(Duration::from_millis(300));
    let closed = desk.press(&help, "close help");
    assert!(closed.frame == third.frame, "the table is as it was");
    std::thread::sleep(HELD);
    unchanged(desk, &third, "a Space held across Help reads nothing");
    desk.release("space");
    unchanged(desk, &third, "letting go reads nothing");

    let folded = desk.press(&third, "fold");
    folded.expect("You fold.").expect("178");
    assert_eq!(folded.control("balloon"), None, "the fold answers Dorn");
    in_table_talk(&folded, "nowhere else to be");
    desk.keep(&folded, "the-fold-answers-dorn");
}

const CONTINUE: Input = Click("continue");
const CALL: Input = Click("call");
const NEXT: Input = Click("next");
const SPACE: Input = Tap("space");
const ENTER: Input = Tap("Return");

// The first sentence of each of them after the bet of 20.
const BRAM: &str = "All of it, then.";
const CALLA: &str = "I\u{2019}ll look.";
const DORN: &str = "I threw away a six, and now the board shows me its twin.";

/// Inputs that come in one frame, a line on show that tells what they did to the hand, all that
/// Table Talk then holds, and the sentences that wait then, each read with Next.
type Together = (
    &'static [Input],
    &'static str,
    &'static str,
    &'static [&'static str],
);

/// How many are tried side by side, each in a window of its own. A journey that compares two deals
/// opens as many.
const SIDE_BY_SIDE: usize = 2;

/// #61: two inputs that a slow frame holds together put no line in Table Talk that was never on
/// show, apart from the rest of a speech that was, and lose none that they would not lose one at a
/// time.
///
/// These are the ordered pairs of Continue, a move, Next, Space and Enter in the reply field, but
/// for Continue and a move. The table never shows both. The second can be pressed only once a
/// later frame has drawn it.
///
/// The window takes them one after another (#65), but for Space and Enter after a click. Those
/// count for the sentence that was on show and the reply that was typed when they came. So Space
/// after Continue reads Bram's line before Dorn's comes, where Next after Continue reads it once
/// Dorn's has taken the place of Calla's behind it.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn two_inputs_in_one_frame_lose_no_line() {
    let bram = "Bram All of it, then.";
    let bram_and_reply = "Bram All of it, then. You Fine";
    let nobody_waits: &[Together] = &[
        (&[CONTINUE, CONTINUE], "Calla calls 30.", "", &[BRAM, CALLA]),
        (&[ENTER, CONTINUE], "Bram raises to 30", "You Fine", &[BRAM]),
    ];
    let folds = "Dorn folds.";
    let calla_held: &[Together] = &[
        (&[CONTINUE, SPACE], folds, bram, &[CALLA, DORN]),
        (&[SPACE, CONTINUE], folds, bram, &[CALLA, DORN]),
        (&[CONTINUE, ENTER], folds, bram_and_reply, &[CALLA, DORN]),
        (&[ENTER, CONTINUE], folds, bram_and_reply, &[CALLA, DORN]),
        (&[NEXT, CONTINUE], folds, bram, &[CALLA, DORN]),
        (&[CONTINUE, NEXT], folds, bram, &[DORN]),
    ];
    let (called, undecided) = ("You call 10.", "Your decision");
    let dorn_held: &[Together] = &[
        (&[CALL, CALL], called, bram, &[DORN]),
        (&[CALL, SPACE], called, bram, &[DORN]),
        (&[SPACE, CALL], called, bram, &[DORN]),
        (&[CALL, ENTER], called, bram_and_reply, &[DORN]),
        (&[ENTER, CALL], called, bram_and_reply, &[DORN]),
        (&[CALL, NEXT], called, bram, &[DORN]),
        (&[NEXT, CALL], called, bram, &[DORN]),
        (&[NEXT, NEXT], undecided, bram, &[DORN]),
        (&[NEXT, SPACE], undecided, bram, &[DORN]),
        (&[SPACE, NEXT], undecided, bram, &[DORN]),
        (&[NEXT, ENTER], undecided, bram_and_reply, &[DORN]),
        (&[ENTER, NEXT], undecided, bram_and_reply, &[DORN]),
        (&[SPACE, SPACE], undecided, bram, &[DORN]),
        (&[SPACE, ENTER], undecided, bram_and_reply, &[DORN]),
        (&[ENTER, SPACE], undecided, bram_and_reply, &[DORN]),
        (&[ENTER, ENTER], undecided, bram_and_reply, &[DORN]),
    ];
    each_in_one_frame(&[
        ("bet-20", nobody_waits),
        ("calla-held-behind-bram", calla_held),
        ("dorn-held-behind-bram", dorn_held),
    ]);
}

/// #65: presses that a slow frame holds together do what they do one after another. The pointer
/// travels between the clicks in that time. An amount is bet as it was set, by More or by typing,
/// a reply is sent whole, and Space reads nothing that was not on show when it was pressed.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn presses_in_one_frame_count_one_after_another() {
    const BET: Input = Click("bet");
    // This hand opens at the decision, with no amount in the field yet. The least bet is 2.
    let to_bet: &[Together] = &[
        (&[Click("more"), BET], "You bet 3.", "", &[]),
        (&[Click("amount"), Type("20"), BET], "You bet 20.", "", &[]),
    ];
    const TYPED: Input = Type("Well folded, My friend");
    let nobody_waits: &[Together] = &[(
        &[Click("reply"), TYPED, ENTER, CONTINUE],
        "Bram raises to 30",
        "You Well folded, My friend",
        &[BRAM],
    )];
    let bram_and_reply = "Bram All of it, then. You Fine";
    let calla_held: &[Together] = &[(
        &[ENTER, CONTINUE, SPACE],
        "Dorn folds.",
        bram_and_reply,
        &[CALLA, DORN],
    )];
    each_in_one_frame(&[
        ("the-flop", to_bet),
        ("bet-20", nobody_waits),
        ("calla-held-behind-bram", calla_held),
    ]);
}

/// Tries each of these on its hand, and names every one that goes wrong.
fn each_in_one_frame(hands: &[(&'static str, &[Together])]) {
    let all = hands.iter().flat_map(|(hand, together)| {
        let together = together.iter();
        together.map(move |inputs| (*hand, inputs))
    });
    let all: Vec<(&str, &Together)> = all.collect();
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let shares = all.chunks(all.len().div_ceil(SIDE_BY_SIDE));
        let windows = shares.map(|share| {
            scope.spawn(move || {
                let wrong = share.iter().filter_map(|(hand, inputs)| {
                    let what = in_one_frame(hand, inputs).err()?;
                    Some(format!("{:?} on {hand}: {what}", inputs.0))
                });
                wrong.collect::<Vec<String>>()
            })
        });
        let windows: Vec<_> = windows.collect();
        let wrong = windows.into_iter().map(|it| it.join().expect("a window"));
        wrong.flatten().collect()
    });
    let count = wrong.len();
    assert!(count == 0, "{count} are wrong:\n{}", wrong.join("\n"));
}

/// Sends inputs in one frame to a window of its own on `hand`, and tells what is not as it should
/// be. If Enter is one of them and they type nothing to send, a reply is typed before.
fn in_one_frame(hand: &str, (inputs, played, said, waits): &Together) -> Result<(), String> {
    // A step that waits in vain ends the test before it can name its inputs.
    println!("{inputs:?} on {hand}");
    let desk = &mut Desk::open_on(hand, "in_one_frame", STILLS);
    let mut before = desk.look();
    let types = inputs.iter().any(|it| matches!(it, Type(_)));
    if inputs.contains(&ENTER) && !types {
        before = desk.press(&before, "reply");
        desk.type_text("Fine");
        before = desk.after(&before);
    }
    desk.held_up(&before, inputs);
    let mut now = desk.after(&before);
    let within = |screen: &Screen, part| match screen.control(part) {
        Some(_) => screen.words_in(part),
        None => String::new(),
    };
    if !now.words().iter().any(|line| line.contains(played)) {
        let shown = now.words();
        return Err(format!("{played:?} is not on show, only {shown:?}"));
    }
    let talk = within(&now, "table talk");
    if talk != *said {
        return Err(format!("Table Talk holds {talk:?}, not {said:?}"));
    }
    for (read, line) in waits.iter().enumerate() {
        if read > 0 {
            now = desk.press(&now, "next");
        }
        let balloon = within(&now, "balloon");
        if !balloon.contains(line) {
            return Err(format!("the balloon holds {balloon:?}, not {line:?}"));
        }
    }
    Ok(())
}
