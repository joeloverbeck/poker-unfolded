//! #291. Listen at the speakers while playing through the window.
use super::at_the_table::with_stacks;
use super::hear_the_room::starts as listen;
use super::moving::seconds;
use super::*;
use crate::room::{Mixer, Start};

#[test]
fn each_blind_sounds_when_its_chips_reach_the_pot_even_a_short_big_blind() {
    for big in [1, 2] {
        let mut hand = with_stacks(Seat::D, [20, big, 20, 20], never);
        let mut room = hand.speakers();
        let mut previous = None;
        for (seat, before) in [(0, 0), (1, 1)] {
            hand.stop_within(Duration::ZERO);
            hand.until_due();
            let mut heard = Vec::new();
            for step in 0..=30 {
                hand.on_to(seconds(step as f32 * 0.05));
                let landed = hand.reads(seat).pots[0] > before;
                heard.extend(
                    listen(&mut room)
                        .into_iter()
                        .filter(|s| !matches!(s.sound, "deal" | "turn")),
                );
                // The number takes a fraction of a second to count up after contact.
                if step <= 6 || landed {
                    assert_eq!(heard.len(), usize::from(landed), "seat {seat}, step {step}");
                }
                if !hand.moves() {
                    break;
                }
            }
            let [blind] = &heard[..] else {
                panic!("{heard:?}")
            };
            assert_eq!((blind.sound, blind.gain), ("pot-in", 0.87));
            assert!(blind.pan.abs() < 0.01);
            assert_ne!(previous, Some(blind.take));
            previous = Some(blind.take);
            hand.next();
            assert!(listen(&mut room).is_empty());
        }
    }
}

/// Listen from the first picture of this event through the last, including
/// one more redraw at rest. Waiting on a seat has no sound of its own.
fn next_event(hand: &mut Played, room: &mut Mixer, action: Option<Action>) -> Vec<Start> {
    let before = hand.position();
    if let Some(action) = action {
        hand.stop_within(Duration::ZERO);
        hand.act(action);
    } else {
        while hand.position() == before {
            hand.stop_within(Duration::ZERO);
            hand.until_due();
        }
    }
    let mut heard = listen(room);
    for step in 1..=240 {
        if !hand.moves() {
            break;
        }
        hand.on_to(seconds(step as f32 * 0.05));
        heard.extend(listen(room));
    }
    assert!(!hand.moves());
    hand.frame();
    assert!(listen(room).is_empty());
    heard
}

fn names_of(heard: &[Start]) -> Vec<&'static str> {
    heard.iter().map(|it| it.sound).collect()
}

pub(super) fn worked(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.seat, view.target) {
        (Seat::B, 20) => Action::Raise { to: 30 },
        (Seat::D, 30) => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

#[test]
fn the_worked_flop_sounds_only_when_an_action_is_shown() {
    use running_evening::{Asks, Expression, Line, To};
    let members = Answers::of(worked, |_| None).who_say(|question| {
        (question.seat == Seat::D
            && question.view.target == 30
            && matches!(question.asks, Asks::Decide(_)))
        .then(|| Line {
            to: To::Table,
            words: "I threw away a six.".into(),
            expression: Expression::Sly,
        })
    });
    let mut hand = three_pots(members);
    let mut room = hand.speakers();
    let mut takes = Vec::new();
    // Two blinds, C, D and the owner calling, then B checks.
    for (i, action) in [None, None, None, None, Some(Action::Call)]
        .into_iter()
        .enumerate()
    {
        let mut heard = next_event(&mut hand, &mut room, action);
        if i == 1 {
            heard.retain(|s| !matches!(s.sound, "deal" | "turn"));
        }
        if i == 3 {
            assert_eq!(names_of(&heard), ["decision", "pot-in"]);
        } else {
            assert_eq!(names_of(&heard), ["pot-in"]);
        }
        takes.push(heard.last().unwrap().take);
    }
    let check = next_event(&mut hand, &mut room, None);
    assert_eq!(names_of(&check), ["check"]);
    assert!(check[0].pan < -0.15 && check[0].pan > -0.33);
    assert_eq!(check[0].gain, 0.74);
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["decision", "under", "deck", "turn", "spread"]
    ); // Flop
    hand.writes("amount", "50");
    assert!(listen(&mut room).is_empty());
    for action in [Some(Action::Bet { to: 20 }), None, None] {
        let heard = next_event(&mut hand, &mut room, action);
        assert_eq!(names_of(&heard), ["pot-in"]);
        takes.push(heard[0].take);
    }
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["line", "under", "under", "deck"]
    ); // D folds
    assert!(hand.says("I threw away a six."));
    hand.click("next");
    hand.frame();
    assert_eq!(names_of(&listen(&mut room)), ["decision"]);
    hand.next();
    assert!(hand.says("Call 10"));
    let pending = hand.table().live_view().moment;
    hand.does(Press::act(pending, Action::Raise { to: 50 }));
    assert!(hand.table().refusal.is_some());
    assert!(listen(&mut room).is_empty());
    for press in [
        Press::OpenHelp,
        Press::CloseHelp,
        Press::Pause,
        Press::Resume,
    ] {
        hand.presses(press);
        assert!(listen(&mut room).is_empty());
    }
    assert_eq!(hand.table().live_view().moment, pending);
    assert_eq!(hand.reads(0).stack, 178);
    let call = next_event(&mut hand, &mut room, Some(Action::Call));
    assert_eq!(names_of(&call), ["pot-in"]);
    assert_eq!(hand.reads(0).stack, 168);
    hand.does(Press::act(pending, Action::Call));
    assert!(listen(&mut room).is_empty());
    assert_eq!(hand.reads(0).stack, 168);
    assert!(takes.windows(2).all(|pair| pair[0] != pair[1]));
    takes[..7].sort();
    assert_eq!(takes[..7], [1, 2, 3, 4, 5, 6, 7]);
}

fn on_the_turn(deal: StagedDeal) -> Played {
    let mut hand = at_the_table(staged_hand::table(), deal, Answers::of(worked, |_| None));
    for action in [Action::Call, Action::Bet { to: 20 }, Action::Call] {
        hand.watch();
        hand.act(action);
    }
    hand.watch();
    assert_eq!(hand.reads(0).pots, [98]);
    hand
}

#[test]
fn the_unmatched_twelve_come_back_before_a_split_to_two_stacks() {
    let mut hand = on_the_turn(staged_hand::cards());
    let mut room = hand.speakers();
    let bet = next_event(&mut hand, &mut room, Some(Action::Bet { to: 80 }));
    let call = next_event(&mut hand, &mut room, None);
    assert_eq!(names_of(&bet), ["pot-in"]);
    assert_eq!(names_of(&call), ["pot-in"]);
    assert_eq!(hand.reads(0).stack, 88);
    let returned = next_event(&mut hand, &mut room, None);
    assert_eq!(names_of(&returned), ["stack"]);
    assert_eq!(returned[0].gain, 0.82);
    assert!(returned[0].pan < -0.15);
    assert_eq!(hand.reads(0).stack, 100);
    assert_eq!(hand.reads(0).pots, [98, 136]);
    // The automatic river and the reveal. No invented check or early award.
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["under", "deck", "turn"]
    );
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["turn"; 4]
    );
    hand.stop_within(seconds(0.5));
    hand.until_due();
    assert!(!hand.in_the_air().is_empty());
    assert!(listen(&mut room).is_empty());
    // Chips leave 21 ms apart. Both first arrivals are in this same slow picture.
    hand.on_to(seconds(0.95));
    let split = listen(&mut room);
    assert_eq!(names_of(&split), ["stack", "stack"]);
    assert_ne!(split[0].take, split[1].take);
    assert!(split.iter().any(|it| it.pan == returned[0].pan));
    assert!(split.iter().any(|it| it.pan.abs() < 0.1));
    hand.next();
    assert!(listen(&mut room).is_empty());
    assert_eq!([0, 2].map(|i| hand.reads(i).stack), [168, 68]);
    assert_eq!(hand.reads(1).pots, [98]);

    // The main pot moves left to B. Subtract the same room without the
    // movement to hear where the slide is in the actual stereo samples.
    let mut slide = hand.speakers();
    let mut quiet = hand.speakers();
    hand.stop_within(Duration::ZERO);
    hand.until_due();
    let mut balance = Vec::new();
    for time in [0., 0.45, 0.95] {
        hand.on_to(seconds(time));
        let mut out = [0.; 4096];
        let mut background = [0.; 4096];
        slide.play(&mut out);
        quiet.play(&mut background);
        let heard = slide.starts();
        if time == 0. {
            assert_eq!(names_of(&heard), ["pot-move"]);
            assert_eq!(heard[0].gain, 0.88);
            assert!(heard[0].pan.abs() < 0.06);
        } else {
            assert!(heard.is_empty());
        }
        let energy = [0, 1].map(|ear| {
            (ear..out.len())
                .step_by(2)
                .map(|i| (out[i] - background[i]).powi(2))
                .sum::<f32>()
        });
        balance.push(energy[0] / energy[1]);
    }
    assert!(
        balance[0] < balance[1] && balance[1] < balance[2] && balance[2] > 1.4,
        "{balance:?}"
    );
    hand.next();
    assert_eq!(hand.reads(1).stack, 98);
    for press in [
        Press::Earlier,
        Press::BackToNow,
        Press::OpenHelp,
        Press::CloseHelp,
    ] {
        hand.presses(press);
        assert!(listen(&mut slide).is_empty());
    }
}

#[test]
fn fresh_chips_sound_once_on_the_sheet_and_at_the_table() {
    for (button, plays, members) in [
        ("top up", calls as fn(&View) -> Action, slowly as Sends),
        ("buy in", most, super::at_the_sheet::buys_in_slowly),
    ] {
        let mut hand = known(members);
        hand.plays_up_to_the_sheet(plays);
        let mut room = hand.speakers();
        assert!(listen(&mut room).is_empty());
        let before = hand.position();
        hand.click(button);
        hand.frame();
        assert_eq!(hand.position(), before + 1);
        assert_eq!(hand.table().view().members[&Seat::A].stack, 200);
        let heard = listen(&mut room);
        assert_eq!(names_of(&heard), ["stack"]);
        assert!(heard[0].pan < -0.15);
        hand.next();
        assert!(listen(&mut room).is_empty());
    }
    let mut hand = super::at_the_sheet::you_win_all(super::at_the_sheet::buys_in_slowly, |_| None);
    let mut room = hand.speakers();
    let heard = next_event(&mut hand, &mut room, None);
    assert!(matches!(
        hand.table().view().history.last(),
        Some(Event::Rebought { amount: 200, .. })
    ));
    assert_eq!(names_of(&heard), ["stack"]);
}

#[test]
fn two_buy_ins_that_come_on_show_together_reach_both_stacks() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, |question, _| {
        vec![(Duration::from_millis(100), reply(question, most))]
    });
    hand.plays_up_to_the_sheet(most);
    let mut room = hand.speakers();
    // Let the first rebuy come on show. The other member answers while it
    // is still there. Buying in ourselves brings both new stacks on at once.
    hand.watch_for(|it| matches!(it, Event::Rebought { .. }));
    let _ = listen(&mut room);
    let before = hand.position();
    hand.later(Duration::from_millis(200));
    assert_eq!(hand.position(), before);
    hand.click("buy in");
    hand.frame();
    assert_eq!(hand.position(), before + 2);
    let heard = listen(&mut room);
    assert_eq!(names_of(&heard), ["stack", "stack"]);
    assert_ne!(heard[0].pan, heard[1].pan);
    hand.frame();
    assert!(listen(&mut room).is_empty());
}

#[test]
fn finishing_a_shower_drops_its_unplayed_contacts_and_keeps_the_call() {
    let raises = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.target) {
            (Seat::D, 2) => Action::Raise { to: 30 },
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(raises);
    let mut room = hand.speakers();
    while hand.table().choices().is_none() {
        hand.stop_within(seconds(0.9));
        hand.until_due();
    }
    assert!(!hand.in_the_air().is_empty());
    // The device hasn't asked for a sample between D's first landing and this click.
    hand.stop_within(Duration::ZERO);
    hand.act(Action::Call);
    assert!(listen(&mut room).is_empty());
    hand.on_to(seconds(0.9));
    assert_eq!(names_of(&listen(&mut room)), ["pot-in"]);
    hand.next();
    assert!(listen(&mut room).is_empty());
    assert_eq!(hand.reads(0).stack, 170);
}

#[test]
fn the_transfer_to_a_pan_and_the_next_call_into_both_pots() {
    let mut hand = with_stacks(Seat::C, [200, 200, 200, 40], super::chips_falling::two_pots);
    let mut room = hand.speakers();
    for _ in 0..4 {
        next_event(&mut hand, &mut room, None); // Blinds, B raises, C folds
    }
    let divided = next_event(&mut hand, &mut room, None);
    assert_eq!(names_of(&divided), ["decision", "pot-in", "pot-in"]);
    assert!(divided[1].pan.abs() < 0.01 && divided[2].pan > 0.);
    assert_eq!(hand.reads(3).stack, 0);
    let both = next_event(&mut hand, &mut room, Some(Action::Call));
    assert_eq!(names_of(&both), ["pot-in", "pot-in"]);
    assert!(both[0].pan * both[1].pan < 0.);
    assert_eq!(hand.reads(0).pots, [120, 120]);
}

fn without(mut table: StagedTable, mut deal: StagedDeal, away: &[Seat], sends: Sends) -> Played {
    for seat in away {
        table.members.remove(seat);
        deal.private_cards.remove(seat);
    }
    at_the_table(table, deal, Answers::of(sends, |_| None))
}

#[test]
fn no_small_blind_at_an_empty_place_and_no_action_by_a_dead_button() {
    use Seat::*;
    for (button, previous, away, expected) in [(B, C, C, vec![D]), (D, A, D, vec![A, B])] {
        let mut table = super::at_the_table::table_with(button, [20; 4]);
        table.previous_big_blind = Some(previous);
        let mut hand = without(table, staged_hand::cards(), &[away], never);
        let mut room = hand.speakers();
        let mut posted = Vec::new();
        while hand.table().view().private_cards.is_none() {
            let mut heard = next_event(&mut hand, &mut room, None);
            heard.retain(|s| !matches!(s.sound, "deal" | "turn"));
            if button == B {
                assert_eq!(names_of(&heard), ["decision", "pot-in"]);
            } else {
                assert_eq!(names_of(&heard), ["pot-in"]);
            }
            let Some(Event::BlindPosted { seat, .. }) = hand.table().view().history.last() else {
                panic!("only blinds before the deal");
            };
            posted.push(*seat);
        }
        assert_eq!(posted, expected);
    }
}

#[test]
fn heads_up_one_chip_returns_before_two_slide_to_the_same_seat() {
    use Seat::*;
    let table = super::at_the_table::table_with(A, [20; 4]);
    let mut hand = without(table, staged_hand::cards(), &[C, D], never);
    let mut room = hand.speakers();
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["pot-in"]
    );
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        [
            "decision", "pot-in", "deal", "deal", "deal", "turn", "deal", "turn"
        ]
    );
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, Some(Action::Fold))),
        ["under", "under", "deck"]
    );
    hand.stop_within(seconds(0.55));
    hand.until_due();
    assert_eq!(hand.reads(1).stack, 18);
    assert!(listen(&mut room).is_empty());
    // One slow picture goes past both the landing and the end of the count.
    hand.pass(seconds(0.26));
    hand.frame();
    let back = listen(&mut room);
    assert_eq!(names_of(&back), ["stack"]);
    assert_eq!(hand.reads(1).stack, 19);
    let award = next_event(&mut hand, &mut room, None);
    assert_eq!(names_of(&award), ["pot-move"]);
    assert_eq!(hand.reads(1).stack, 21);
    assert!(hand.table().view().board.is_empty());
}

fn odd_chip() -> Played {
    let table = super::at_the_table::table_with(Seat::C, [20; 4]);
    let deal = cards(["2♥ 3♦", "4♥ 5♣", "7♣ 2♠", "9♣ T♣"], "A♠ K♠ Q♠ J♠ T♠");
    let plays = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.board.len()) {
            (Seat::C, 0) => Action::Raise { to: 5 },
            (Seat::C, _) => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    without(table, deal, &[Seat::D], plays)
}

#[test]
fn fifteen_chips_pay_eight_and_seven_with_one_sound_at_each_stack() {
    let mut hand = odd_chip();
    let mut room = hand.speakers();
    let mut taps = Vec::new();
    while !hand.table().hand_is_over() {
        let action = hand.table().choices().map(|_| calls(hand.table().view()));
        let mut heard = next_event(&mut hand, &mut room, action);
        heard.retain(|s| !matches!(s.sound, "under" | "deck" | "turn" | "deal" | "spread"));
        match hand.table().view().history.last() {
            Some(Event::PotAwarded(_)) => {
                assert_eq!(names_of(&heard), ["stack", "stack"]);
                assert!(heard[0].pan < -0.15 && heard[1].pan < -0.15);
                assert_ne!(heard[0].pan, heard[1].pan);
            }
            Some(Event::Acted {
                action: Action::Check,
                ..
            }) => {
                assert_eq!(names_of(&heard), ["check"]);
                taps.push(heard[0].pan);
            }
            _ if hand.table().choices().is_some() => {
                assert_eq!(heard[0].sound, "decision");
                assert!(heard[1..].iter().all(|it| it.sound == "pot-in"));
            }
            _ => assert!(heard.iter().all(|it| it.sound == "pot-in")),
        }
    }
    assert_eq!(taps, [0., -0.26, 0., -0.26, 0., -0.26]);
    assert_eq!([0, 1, 2].map(|i| hand.reads(i).stack), [23, 22, 15]);
}

#[test]
fn the_same_visible_hand_has_the_same_starts_even_after_folding() {
    fn hear(deal: StagedDeal, fold: bool, through_showdown: bool) -> Vec<(Moment, Start)> {
        let mut hand = at_the_table(staged_hand::table(), deal, Answers::of(worked, |_| None));
        let mut room = hand.speakers();
        let mut heard = Vec::new();
        while !hand.table().hand_is_over() {
            let view = hand.table().live_view();
            if !through_showdown && view.board.len() == 5 {
                break;
            }
            let action = hand
                .table()
                .choices()
                .map(|_| match (view.board.len(), view.target) {
                    (3, 0) => Action::Bet { to: 20 },
                    (3, 30) if fold => Action::Fold,
                    (4, _) => Action::Bet { to: 80 },
                    _ => Action::Call,
                });
            for sound in next_event(&mut hand, &mut room, action) {
                heard.push((hand.table().view().moment, sound));
            }
        }
        hand.presses(Press::Earlier);
        assert!(listen(&mut room).is_empty());
        // Check the return itself. Waiting out a double click can also
        // advance live play from the river to the actual showdown.
        hand.clicks(Press::BackToNow, 1);
        assert!(listen(&mut room).is_empty());
        heard
    }
    let different = |seat, first: &str, second: &str| {
        let mut deal = staged_hand::cards();
        deal.private_cards
            .insert(seat, [first.parse().unwrap(), second.parse().unwrap()]);
        deal
    };
    for fold in [false, true] {
        assert_eq!(
            hear(staged_hand::cards(), fold, true),
            hear(different(Seat::D, "Q♣", "T♣"), fold, true)
        );
        assert_eq!(
            hear(staged_hand::cards(), fold, false),
            hear(different(Seat::B, "Q♥", "5♥"), fold, false)
        );
    }
}

#[test]
fn a_reconnection_leaves_the_same_decision_quiet_until_the_member_calls() {
    let members = Answers::of(slowly, |_| None).who_doze(
        super::waking::calla_ends_deciding,
        super::waking::only_by_a_fresh_session,
    );
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.until_it_says("Calla has dozed off.");
    let mut room = hand.speakers();
    let pending = hand.table().view().moment;
    hand.presses(Press::Wake(Seat::C));
    hand.later(3 * SECOND);
    assert!(hand.on_show("wake"));
    hand.presses(Press::Wake(Seat::C));
    hand.until_it_says("Coming back");
    hand.until_it_says("Deciding");
    assert_eq!(hand.table().view().moment, pending);
    assert!(listen(&mut room).is_empty());
    assert_eq!(
        names_of(&next_event(&mut hand, &mut room, None)),
        ["pot-in"]
    );
}

pub const HORN: bevy::prelude::Vec2 = bevy::prelude::Vec2::new(1734., 92.);

#[test]
fn the_horn_changes_a_split_in_flight_at_both_stacks() {
    let split = |loud: bool| {
        let mut hand = odd_chip();
        if loud {
            hand.move_to(HORN);
            hand.turns_the_wheel(-10.);
        }
        let mut room = hand.speakers();
        super::to_the_winner::until_it_goes(&mut hand, 1, calls);
        hand.on_to(seconds(0.9));
        let mut out = vec![0.; 48000];
        room.play(&mut out[..4096]);
        assert_eq!(names_of(&room.starts()), ["stack", "stack"]);
        hand.move_to(HORN);
        hand.turns_the_wheel(if loud { 10. } else { -10. });
        room.play(&mut out[4096..]);
        assert!(room.starts().is_empty());
        assert!(out.iter().all(|v| v.abs() < 1.));
        out
    };
    check_levels(split, 4096);
}

pub fn check_levels(play: impl Fn(bool) -> Vec<f32>, change: usize) {
    let (up, down) = (play(false), play(true));
    let half = 10_f32.powf(-9.57447 / 20.);
    for (i, (&a, &b)) in up.iter().zip(&down).enumerate() {
        let difference = match i {
            _ if i < change => a - b * half,
            _ if i < change + 384 => continue, // Four milliseconds to the new level
            _ => b - a * half,
        };
        assert!(difference.abs() < 0.00001);
    }
}

#[test]
fn silence_cuts_off_a_sliding_pot_and_returning_never_restarts_it() {
    enum Interruption {
        Focus,
        Pause,
        Sock,
    }
    use Interruption::*;
    for interrupt in [Focus, Pause, Sock] {
        let mut hand = known(slowly);
        let mut room = hand.speakers();
        super::to_the_winner::until_it_goes(&mut hand, 1, calls);
        assert_eq!(names_of(&listen(&mut room)), ["pot-move"]);
        let toggle = |hand: &mut Played, back: bool| match interrupt {
            Focus => hand.focus(back),
            Pause => hand.presses(if back { Press::Resume } else { Press::Pause }),
            Sock => {
                hand.click_at(HORN);
                hand.next();
            }
        };
        toggle(&mut hand, false);
        let mut out = [0.; 16384];
        room.play(&mut out);
        assert_eq!(
            out[..14400].iter().any(|&v| v != 0.),
            matches!(interrupt, Pause)
        );
        assert!(out[14400..].iter().all(|&v| v == 0.));
        toggle(&mut hand, true);
        room.play(&mut out);
        assert!(out.iter().any(|&v| v != 0.));
        assert!(room.starts().is_empty());
        assert_eq!(hand.reads(1).stack, 206);
    }
}
