//! Round 11. One horn for the hall and the table. The position and artwork
//! change with the room. The remembered level and the sock go with the owner.

mod motion;

use std::time::Duration;

use bevy::input::mouse::MouseScrollUnit;
use bevy::input_focus::AcquireFocus;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::{CursorLeft, PrimaryWindow, RequestRedraw};
use poker_files::Folder;

use crate::art;
use crate::by_itself::Clock;
use crate::going::Place;
use crate::named::Control;
use crate::paint::{Parent, STILL, at, covering, pictured};
use crate::play::Table;
use motion::Motion;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Volume {
    level: u8,
    muted: bool,
}

impl Volume {
    fn read(folder: &Folder) -> Option<Self> {
        let note = folder.volume().ok()??;
        let (number, state) = note.trim_end().split_once(' ')?;
        let level = number.parse().ok()?;
        let muted = match state {
            "on" => false,
            "muted" => true,
            _ => return None,
        };
        (6..=100).contains(&level).then_some(Self { level, muted })
    }

    fn turn(&mut self, mut steps: i32) {
        if self.muted {
            if steps <= 0 {
                return;
            }
            self.muted = false;
            steps -= 1;
        }
        self.level = (self.level as i32 + 5 * steps.clamp(-20, 20)).clamp(6, 100) as u8;
    }

    fn gold(self, wave: usize) -> f32 {
        if self.muted {
            return 0.;
        }
        let least = if wave == 0 { 0.45 } else { 0. };
        (self.level as f32 * 0.03 - wave as f32).clamp(least, 1.)
    }
}

#[derive(Clone, Copy)]
struct Position {
    origin: Vec2,
    open: [f32; 3],
    scale: f32,
    quiet: f32,
    loud: f32,
    reach: Vec2,
}

const TABLE: Position = Position {
    origin: Vec2::new(1690., 92.),
    open: [126., 186., 250.],
    scale: 1.7,
    quiet: 122.,
    loud: 301.,
    reach: Vec2::new(315., 147.),
};

const HALL: Position = Position {
    origin: Vec2::new(1942., 1550.),
    open: [122., 172., 226.],
    scale: 1.45,
    quiet: 118.,
    loud: 270.,
    reach: Vec2::new(284., 127.),
};

impl Position {
    fn area(self, open: bool) -> Rect {
        let reach = if open {
            self.reach
        } else {
            Vec2::new(164., 96.)
        };
        Rect::from_corners(
            self.origin - Vec2::new(5., reach.y / 2.),
            self.origin + reach * Vec2::new(1., 0.5),
        )
    }

    fn level(self, x: f32) -> u8 {
        let part = ((x - self.quiet) / (self.loud - self.quiet)).clamp(0., 1.);
        (6. + part * 94.).round() as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grip {
    Horn,
    Waves,
    Gap,
}

#[derive(Resource)]
pub struct Horn {
    folder: Option<Folder>,
    volume: Volume,
    kept: Volume,
    place: Place,
    over: Option<Grip>,
    held: Option<Grip>,
    notches: f32,
    motion: Motion,
    pub moving: bool,
}

pub fn add(app: &mut App, folder: Option<&Folder>) {
    let volume = folder.and_then(Volume::read).unwrap_or(Volume {
        level: 50,
        muted: false,
    });
    app.insert_resource(Horn {
        folder: folder.cloned(),
        volume,
        kept: volume,
        place: if folder.is_some() {
            Place::Hall
        } else {
            Place::Table
        },
        over: None,
        held: None,
        notches: 0.,
        motion: Motion::new(volume),
        moving: false,
    });
    let mut images = app.world_mut().resource_mut::<Assets<Image>>();
    let paintings = Paintings::read(&mut images);
    app.insert_resource(paintings);
}

impl Horn {
    pub fn level(&self) -> u8 {
        if self.volume.muted {
            0
        } else {
            self.volume.level
        }
    }

    fn position(&self) -> Option<Position> {
        match self.place {
            Place::Table => Some(TABLE),
            Place::Hall => Some(HALL),
            Place::Sheet => None,
        }
    }

    fn open(&self) -> bool {
        self.over.is_some() || self.held.is_some()
    }

    pub fn takes(&mut self, input: &PointerInput, window: &Window, now: Duration) -> bool {
        let Some(position) = self.position() else {
            return false;
        };
        if input.pointer_id != PointerId::Mouse {
            return false;
        }
        let size = window.size();
        let scale = (size / STILL).min_element();
        let point = (input.location.position - size / 2.) / scale + STILL / 2.;
        let x = point.x - position.origin.x;
        self.over = position.area(self.open()).contains(point).then_some({
            if x <= 88. {
                Grip::Horn
            } else if x < position.quiet {
                Grip::Gap
            } else {
                Grip::Waves
            }
        });
        let before = self.volume;
        let mut wheel = None;
        match input.action {
            PointerAction::Press(PointerButton::Primary) if self.over.is_some() => {
                self.held = self.over;
                if self.held == Some(Grip::Horn) {
                    self.motion.press(now);
                }
                if self.held == Some(Grip::Waves) {
                    self.volume = Volume {
                        level: position.level(x),
                        muted: false,
                    };
                }
            }
            PointerAction::Release(PointerButton::Primary) if self.held.is_some() => {
                if self.held.take() == Some(Grip::Horn) && self.over == Some(Grip::Horn) {
                    self.volume.muted = !self.volume.muted;
                }
            }
            PointerAction::Move { .. } if self.held == Some(Grip::Waves) => {
                self.volume = Volume {
                    level: position.level(x),
                    muted: false,
                };
            }
            PointerAction::Scroll { y, unit, .. } if self.open() => {
                self.notches += match unit {
                    MouseScrollUnit::Line => y,
                    MouseScrollUnit::Pixel => y / 40.,
                };
                let steps = self.notches.trunc() as i32;
                if steps != 0 {
                    wheel = Some(steps);
                }
                self.volume.turn(steps);
                self.notches = self.notches.fract();
            }
            _ => return false,
        }
        if before != self.volume || wheel.is_some() {
            self.motion.change(now, before, self.volume, wheel);
        }
        true
    }

    fn keep(&mut self) {
        if self.volume != self.kept
            && let Some(folder) = &self.folder
        {
            let state = if self.volume.muted { "muted" } else { "on" };
            let _ = folder.keep_volume(&format!("{} {state}\n", self.volume.level));
            self.kept = self.volume;
        }
    }
}

#[derive(Component)]
pub struct Wall;

pub fn put(
    mut commands: Commands,
    wall: Single<Entity, With<Wall>>,
    table: Res<Table>,
    mut horn: ResMut<Horn>,
    paintings: Res<Paintings>,
    (clock, mut redraw): (Res<Clock>, MessageWriter<RequestRedraw>),
    (window, mut left): (
        Single<&Window, With<PrimaryWindow>>,
        MessageReader<CursorLeft>,
    ),
) {
    let place = Place::of(&table);
    if left.read().count() > 0 {
        horn.over = None;
    }
    if place != horn.place || (!window.focused && horn.open()) {
        horn.place = place;
        horn.held = None;
        horn.over = None;
        horn.notches = 0.;
    }
    if !horn.is_changed() && !horn.moving {
        return;
    }
    if horn.held.is_none() || table.left {
        horn.keep();
    }
    let mut wall = commands.entity(*wall);
    wall.despawn_children();
    let Some(pos) = horn.position() else {
        horn.moving = false;
        horn.motion = Motion::new(horn.volume);
        return;
    };
    let now = clock.now();
    let open = horn.open();
    let over = horn.over;
    horn.motion.point(now, open, over);
    horn.moving = horn.motion.moving(now);
    if horn.moving {
        redraw.write(RequestRedraw);
    }
    wall.with_children(|parent| {
        let area = if horn.held.is_some() {
            Rect::from_corners(Vec2::ZERO, STILL)
        } else {
            pos.area(horn.open())
        };
        parent
            .spawn((covering(area), Pickable::default()))
            .observe(|mut focus: On<AcquireFocus>| focus.propagate(false));
        paintings.draw(parent, &horn, pos, now);
    });
}

#[derive(Resource)]
pub struct Paintings {
    horn: Handle<Image>,
    under_horn: Handle<Image>,
    sock: Handle<Image>,
    wood: [Handle<Image>; 3],
    shadows: [Handle<Image>; 3],
    pale: [Handle<Image>; 3],
    gold: [Handle<Image>; 3],
}

impl Paintings {
    fn read(images: &mut Assets<Image>) -> Self {
        macro_rules! piece {
            ($name:expr) => {
                art::picture(
                    images,
                    include_bytes!(concat!(
                        "../../art/rounds/11-volume/elements/",
                        $name,
                        ".png"
                    )),
                    $name,
                )
            };
        }
        macro_rules! waves {
            ($finish:literal) => {
                [
                    piece!(concat!("wave-small-", $finish)),
                    piece!(concat!("wave-middle-", $finish)),
                    piece!(concat!("wave-large-", $finish)),
                ]
            };
        }
        let horn = piece!("horn");
        let wood = waves!("wood");
        let mut shadow = |image: &Handle<Image>, height, blur| {
            let picture = images.get(image).expect("a painted piece");
            images.add(art::shadow(picture, height, blur))
        };
        Self {
            under_horn: shadow(&horn, 66, 5),
            shadows: std::array::from_fn(|i| shadow(&wood[i], [36, 56, 78][i], 2)),
            horn,
            sock: piece!("sock"),
            wood,
            pale: waves!("wood-hall"),
            gold: waves!("gold"),
        }
    }

    fn draw(&self, parent: &mut Parent, horn: &Horn, pos: Position, now: Duration) {
        let Vec2 { x, y } = pos.origin;
        let (aside, down, scale, stuffed) = horn.motion.body(now);
        let center = Vec2::new(x + 44. + aside, y + down);
        let size = Vec2::new(88., 66.) * scale;
        let shadow = Rect::from_center_size(center + Vec2::Y * 5., size).inflate(15. * scale);
        parent.spawn(pictured(covering(shadow), self.under_horn.clone()));
        let body = covering(Rect::from_center_size(center, size));
        parent.spawn((pictured(body, self.horn.clone()), Control("horn")));
        if stuffed > 0. {
            let away = 1. - stuffed;
            let center = center + Vec2::new(46., 30.) * away;
            let node = covering(Rect::from_center_size(center, size));
            let mut sock = ImageNode::new(self.sock.clone());
            sock.color.set_alpha(stuffed);
            parent.spawn((
                node,
                sock,
                UiTransform::from_rotation(Rot2::degrees(-24. * away)),
                Pickable::IGNORE,
                Control("sock"),
            ));
        }
        let wood = if horn.place == Place::Hall {
            &self.pale
        } else {
            &self.wood
        };
        for i in 0..3 {
            let folded = [97., 113., 130.][i];
            let (out, scale, fraction) =
                horn.motion.waves[i].shape(now, pos.open[i] - folded, pos.scale);
            let left = x + folded + out;
            let height = [36., 56., 78.][i] * scale;
            let original = [
                Vec2::new(81., 175.),
                Vec2::new(132., 371.),
                Vec2::new(181., 576.),
            ][i];
            let width = height * original.x / original.y;
            let name = ["small wave", "middle wave", "large wave"][i];
            let shadow = Rect::from_center_size(
                Vec2::new(left + width / 2., y + 3.),
                Vec2::new(width, height),
            )
            .inflate(6. * scale);
            parent.spawn(pictured(covering(shadow), self.shadows[i].clone()));
            let wave = at(left, y - height / 2., width, height);
            parent.spawn((pictured(wave, wood[i].clone()), Control(name)));
            if fraction > 0. {
                let gold = height * fraction;
                let top = original.y * (1. - fraction) / 2.;
                let mut image = ImageNode::new(self.gold[i].clone());
                image.rect = Some(Rect::new(0., top, original.x, original.y - top));
                parent.spawn((
                    at(left, y - gold / 2., width, gold),
                    image,
                    Pickable::IGNORE,
                    Control("gold on a wave"),
                ));
            }
        }
    }
}
