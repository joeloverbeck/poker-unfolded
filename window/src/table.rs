//! The table itself: the room, the members in their places, the board and the pot.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use poker_unfolded::{Help, Member, Seat, Status, View};
use staged_hand::{Next, YOU};

use crate::art::{self, Art, CORAL, GOLD, GREY_LILAC, LILAC, MINT, NAVY, WHITE};
use crate::look_back;
use crate::paint::{
    self, Parent, at, centred, edge, empty_place, glass, picture, placed, set, shape, words,
};
use crate::play::{Press, Table, pressed};
use crate::report::Control;
use crate::words as say;

/// The pictures behind everything, which never change.
pub fn room(parent: &mut Parent, art: &Art) {
    let whole = || at(0.0, 0.0, paint::STILL.x, paint::STILL.y);
    picture(parent, whole(), art.wall.clone());
    for (seat, node) in [
        (Seat::B, at(-150.0, 60.0, 1040.0, 1248.0)),
        (Seat::C, at(1176.0, 30.0, 720.0, 864.0)),
        (Seat::D, at(2182.0, 60.0, 1040.0, 1248.0)),
    ] {
        if let Some(portrait) = art.portrait(seat) {
            picture(parent, node, portrait);
        }
    }
    picture(parent, whole(), art.table.clone());
}

/// Everything on the table at the moment on show.
pub fn table(parent: &mut Parent, art: &Art, table: &Table) {
    let (view, help) = (table.view(), table.help());
    title(parent, view);
    for place in &RIVALS {
        rival(parent, art, view, place);
    }
    if view.button == Seat::D {
        // The still draws the button at Dorn's place alone, and the staged hand has it there.
        picture(parent, at(2290.0, 1010.0, 92.0, 92.0), art.button.clone());
        words(parent, 2320.0, 1024.0, set(46.0, 900, NAVY), "D");
    }
    board(parent, art, view, &help);
    pot(parent, art, view);
    you(parent, art, view, &help);
    so_far(parent, table);
}

fn title(parent: &mut Parent, view: &View) {
    words(parent, 64.0, 36.0, set(48.0, 900, WHITE), "The Side Pot");
    let blinds = format!(
        "Blinds {} / {} \u{b7} Hand {}",
        view.blinds.small, view.blinds.big, view.moment.hand
    );
    words(parent, 66.0, 100.0, set(28.0, 600, LILAC), blinds);
    // The still has no such label. It takes the shape of the still's pills.
    let pill = centred(at(386.0, 40.0, 226.0, 60.0));
    parent
        .spawn(glass(pill, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Staged hand"));
    let prepared = "the cards and the others\u{2019} answers are prepared";
    words(parent, 66.0, 140.0, set(24.0, 600, LILAC), prepared);
}

/// Where a rival's things lie.
struct Place {
    seat: Seat,
    plate: Vec2,
    mark: Vec2,
    cards: [Vec2; 2],
    /// The lowest chip of the commitment.
    chips: Vec2,
    committed: Vec2,
    /// The line with their chips from the whole hand, under the chips of this round.
    this_hand: Vec2,
}

/// Bram's and Calla's places are the still's. It shows Dorn folded, with nothing before him, so
/// his cards and chips have places of their own, under his plate and clear of the button.
const RIVALS: [Place; 3] = [
    Place {
        seat: Seat::B,
        plate: Vec2::new(150.0, 944.0),
        mark: Vec2::new(300.0, 1014.0),
        cards: [Vec2::new(610.0, 1092.0), Vec2::new(708.0, 1092.0)],
        chips: Vec2::new(838.0, 1142.0),
        committed: Vec2::new(948.0, 1112.0),
        this_hand: Vec2::new(838.0, 1200.0),
    },
    Place {
        seat: Seat::C,
        plate: Vec2::new(1306.0, 768.0),
        mark: Vec2::new(1580.0, 836.0),
        cards: [Vec2::new(1366.0, 884.0), Vec2::new(1464.0, 884.0)],
        chips: Vec2::new(1596.0, 938.0),
        committed: Vec2::new(1706.0, 910.0),
        this_hand: Vec2::new(1596.0, 996.0),
    },
    Place {
        seat: Seat::D,
        plate: Vec2::new(2462.0, 944.0),
        mark: Vec2::new(2500.0, 1014.0),
        cards: [Vec2::new(2408.0, 1080.0), Vec2::new(2506.0, 1080.0)],
        chips: Vec2::new(2636.0, 1130.0),
        committed: Vec2::new(2746.0, 1100.0),
        this_hand: Vec2::new(2636.0, 1184.0),
    },
];

fn rival(parent: &mut Parent, art: &Art, view: &View, place: &Place) {
    let member = &view.members[&place.seat];
    let deciding = view.decision.is_some_and(|it| it.seat == place.seat);
    let Vec2 { x, y } = place.plate;
    let (stroke, line) = if deciding { (4.0, CORAL) } else { (3.0, WHITE) };
    parent.spawn(shape(
        at(x, y, 460.0, 84.0),
        42.0,
        art::over(art::RAIL, NAVY, 0.94),
        stroke,
        line,
    ));
    words(
        parent,
        x + 36.0,
        y + 8.0,
        set(48.0, 800, WHITE),
        member.name.clone(),
    );
    let chip = art.chips.cream.clone();
    picture(parent, at(x + 264.0, y + 22.0, 60.0, 45.0), chip);
    let stack = member.stack.to_string();
    words(parent, x + 336.0, y + 8.0, set(48.0, 900, GOLD), stack);
    mark(
        parent, place.mark, member, deciding, "Deciding", CORAL, WHITE,
    );

    for (index, Vec2 { x, y }) in place.cards.into_iter().enumerate() {
        if let Some(cards) = member.revealed_cards {
            let navy = edge(3.0, NAVY);
            paint::card(parent, art, x, y, &paint::SHOWN, cards[index], navy);
        } else if member.holds_concealed_cards && member.status != Status::Folded {
            picture(parent, at(x, y, 90.0, 126.0), art.card_back.clone());
        }
    }
    if member.commitment > 0 {
        let Vec2 { x, y } = place.chips;
        paint::chips(parent, art, x, y, member.commitment);
        let Vec2 { x, y } = place.committed;
        number(parent, x, y, 60.0, member.commitment);
    }
    if let Some(this_hand) = say::this_hand(member.commitment, member.contribution) {
        // Where the chips of this round would stand, when there are none.
        let Vec2 { x, y } = match member.commitment {
            0 => place.chips + Vec2::new(0.0, 6.0),
            _ => place.this_hand,
        };
        words(parent, x, y, set(24.0, 600, MINT), this_hand);
    }
}

/// The tag on a plate: folded, all-in, or whose decision it is. A member who has won or got
/// chips back since going all-in has chips again, and is no longer marked.
fn mark(
    parent: &mut Parent,
    place: Vec2,
    member: &Member,
    deciding: bool,
    decides: &str,
    fill: Color,
    ink: Color,
) {
    let (text, fill, ink, spacing) = match member.status {
        Status::Folded => ("FOLDED", art::FOLDED, WHITE, 1.0),
        Status::AllIn if member.stack > 0 => return,
        Status::AllIn => ("ALL-IN", CORAL, WHITE, 1.0),
        Status::In if deciding => (decides, fill, ink, 0.0),
        Status::In => return,
    };
    let tag = Node {
        width: Val::Auto,
        padding: UiRect::horizontal(px(21)),
        ..centred(at(place.x, place.y, 0.0, 52.0))
    };
    parent
        .spawn(shape(tag, 26.0, fill, 4.0, NAVY))
        .with_children(|tag| placed(tag, set(28.0, 900, ink).spaced(spacing), text));
}

/// A number of chips on the felt.
fn number(parent: &mut Parent, x: f32, y: f32, size: f32, chips: u32) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            ..default()
        },
        Text::new(chips.to_string()),
        TextLayout::no_wrap(),
        set(size, 900, WHITE).font(),
        TextShadow {
            offset: Vec2::new(0.0, size / 20.0),
            color: Color::BLACK.with_alpha(0.5),
        },
        Pickable::IGNORE,
    ));
}

fn board(parent: &mut Parent, art: &Art, view: &View, help: &Help) {
    for (index, x) in [1071.0, 1261.0, 1451.0, 1641.0, 1831.0]
        .into_iter()
        .enumerate()
    {
        let Some(card) = view.board.get(index) else {
            parent.spawn(empty_place(at(x, 1166.0, 170.0, 238.0), 20.0));
            continue;
        };
        let edge = playing(help, *card, (4.0, 8.0), 22.0);
        paint::card(parent, art, x, 1166.0, &paint::ON_THE_BOARD, *card, edge);
    }
}

/// The edge of a card: thin gold when it is in the best five, and wide with a glow when it is
/// part of what names the hand.
fn playing(
    help: &Help,
    card: poker_unfolded::Card,
    (thin, wide): (f32, f32),
    glow: f32,
) -> paint::Edge {
    let Some(made) = &help.made_hand else {
        return edge(thin, GOLD);
    };
    let five = &made.best_five;
    match five.cards.iter().position(|playing| *playing == card) {
        Some(place) if place < say::making(five) => paint::Edge {
            glow,
            ..edge(wide, GOLD)
        },
        Some(_) => edge(thin, GOLD),
        None => edge(3.0, NAVY),
    }
}

fn pot(parent: &mut Parent, art: &Art, view: &View) {
    let label = set(30.0, 900, MINT).spaced(3.0);
    words(parent, 2060.0, 1176.0, label, "POT");
    let total = view.pot.total();
    paint::pot_chips(parent, art, total);
    number(parent, 2242.0, 1220.0, 92.0, total);
    let small = set(24.0, 600, MINT);
    if let Some(pots) = say::pots(view) {
        words(parent, 2150.0, 1181.0, small, pots);
    }
    words(parent, 2060.0, 1372.0, small, say::pot_sources(view));
    if let Some(unmatched) = say::unmatched(view) {
        words(parent, 2060.0, 1404.0, small, unmatched);
    }
}

fn you(parent: &mut Parent, art: &Art, view: &View, help: &Help) {
    let member = &view.members[&YOU];
    let deciding = view.decision.is_some_and(|it| it.seat == YOU);
    let tag = Vec2::new(100.0, 1232.0);
    mark(parent, tag, member, deciding, "Your decision", GOLD, NAVY);
    let plate = at(100.0, 1296.0, 476.0, 72.0);
    parent.spawn(shape(
        plate,
        36.0,
        art::over(art::FELT, NAVY, 0.94),
        4.0,
        GOLD,
    ));
    words(parent, 134.0, 1302.0, set(44.0, 800, WHITE), "You");
    let chip = art.chips.cream.clone();
    picture(parent, at(256.0, 1312.0, 58.0, 44.0), chip);
    let stack = member.stack.to_string();
    words(parent, 328.0, 1300.0, set(46.0, 900, GOLD), stack);
    let mint = set(26.0, 600, MINT);
    let this_hand = say::this_hand(member.commitment, member.contribution);
    if member.commitment > 0 {
        let earlier = this_hand.map(|this_hand| format!(" \u{b7} {this_hand}"));
        let earlier = earlier.unwrap_or_default();
        paint::chips(parent, art, 1404.0, 1436.0, member.commitment);
        number(parent, 1514.0, 1416.0, 60.0, member.commitment);
        let digits = member.commitment.to_string().len() as f32;
        let x = 1526.0 + 35.0 * digits;
        words(
            parent,
            x,
            1440.0,
            mint,
            format!("yours, this round{earlier}"),
        );
    } else if let Some(this_hand) = this_hand {
        words(parent, 1404.0, 1440.0, mint, format!("yours: {this_hand}"));
    }

    for (index, x) in [100.0, 346.0].into_iter().enumerate() {
        match view.private_cards {
            Some(cards) => {
                let edge = playing(help, cards[index], (5.0, 9.0), 28.0);
                paint::card(parent, art, x, 1384.0, &paint::YOURS, cards[index], edge);
            }
            None => {
                parent.spawn(empty_place(at(x, 1384.0, 230.0, 322.0), 26.0));
            }
        }
    }
    let name = set(62.0, 900, WHITE);
    words(parent, 620.0, 1425.0, name, say::hand_name(help));
    let line = set(30.0, 600, MINT);
    words(parent, 622.0, 1505.0, line, say::hand_line(help));
    match &help.made_hand {
        Some(made) => {
            let making = say::making(&made.best_five);
            for (index, card) in made.best_five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    edge(3.0, NAVY)
                };
                let x = 620.0 + 86.0 * index as f32;
                paint::card(parent, art, x, 1560.0, &paint::SMALL, card, edge);
            }
        }
        None if help.private_cards.is_some() => {
            let words = "A hand of five starts on the flop.";
            let set = set(25.0, 600, LILAC).line(34.0);
            let place = Node {
                height: Val::Auto,
                ..at(622.0, 1580.0, 400.0, 0.0)
            };
            paint::paragraph(parent, place, set, set, None, words);
        }
        None => {}
    }
}

/// The public history, apart from Table Talk, and the control that goes on with it. The still
/// has no place for either. They take the empty felt at the right, in the panel's look.
fn so_far(parent: &mut Parent, table: &Table) {
    let panel = Node {
        overflow: Overflow::clip(),
        ..at(2420.0, 1222.0, 596.0, 214.0)
    };
    parent
        .spawn((
            glass(panel, 24.0, (art::FELT, 0.9), (2.0, 0.2)),
            Control("so far"),
        ))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            let view = table.view();
            let looking_back = table.looking_back().is_some();
            if looking_back {
                words(panel, 24.0, 22.0, heading, "LOOKING BACK");
                let live = table.live_view().moment.position;
                let at = format!("moment {} of {live}", view.moment.position);
                words(panel, 236.0, 22.0, set(20.0, 600, GREY_LILAC), at);
                look_back::steps(panel, view.moment.position, live);
            } else {
                words(panel, 24.0, 22.0, heading, "SO FAR");
            }
            if view.history.len() > 3 && !looking_back {
                let hint = set(20.0, 600, GREY_LILAC);
                words(panel, 130.0, 22.0, hint, "scroll for the start");
            }
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        ..at(24.0, 70.0, 548.0, 132.0)
                    },
                    ScrollPosition(Vec2::new(0.0, table.scrolled)),
                    Pickable::default(),
                    Control("history"),
                    History,
                ))
                .with_children(|entries| {
                    let last = view.history.len().saturating_sub(1);
                    for (index, event) in view.history.iter().enumerate() {
                        let ink = if index == last { WHITE } else { GREY_LILAC };
                        let set = set(24.0, 600, ink).line(33.0);
                        let node = Node {
                            flex_shrink: 0.0,
                            ..default()
                        };
                        let entry = say::happened(view, event);
                        let gold = paint::set(24.0, 900, if index == last { GOLD } else { ink });
                        paint::paragraph(entries, node, set, gold, None, &entry);
                    }
                });
            if table.next() == Next::Continue && !looking_back {
                let pill = centred(at(366.0, 10.0, 214.0, 54.0));
                panel
                    .spawn(shape(pill, 27.0, NAVY, 4.0, GOLD))
                    .insert(pressed("continue", Press::Continue))
                    .with_children(|pill| {
                        placed(pill, set(28.0, 900, WHITE), "Continue \u{203a}");
                    });
            }
        });
}

/// The entries of the public history, which the owner can scroll.
#[derive(Component)]
pub struct History;

/// Scrolls the public history. It changes nothing that is on show elsewhere.
pub fn scroll(
    turned: On<PointerScroll>,
    mut histories: Query<(&mut ScrollPosition, &ComputedNode), With<History>>,
    mut table: ResMut<Table>,
) {
    let Ok((mut position, node)) = histories.get_mut(turned.entity) else {
        return;
    };
    let line = match turned.unit {
        MouseScrollUnit::Line => 33.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let hidden = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
    position.y = (position.y.min(hidden) - turned.y * line).clamp(0.0, hidden);
    // It is on show already, so nothing has to be drawn again.
    table.bypass_change_detection().scrolled = position.y;
}
