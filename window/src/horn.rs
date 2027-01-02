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
use crate::named::Control;
use crate::paint::{Parent, STILL, at, covering, pictured};
use crate::play::Table;
use crate::tonight::Door;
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Outside,
    Hall,
    Table,
    Covered,
}

impl Place {
    fn of(table: &Table) -> Self {
        if let Some(hall) = table.hall() {
            match hall.door() {
                Door::Open => Self::Hall,
                _ => Self::Outside,
            }
        } else if table.at_the_sheet() || table.help_open {
            // Help puts the owner's best five across the wall where the horn hangs.
            Self::Covered
        } else {
            Self::Table
        }
    }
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

pub fn add(app: &mut App) {
    let volume = Volume {
        level: 50,
        muted: false,
    };
    app.insert_resource(Horn {
        folder: None,
        volume,
        kept: volume,
        place: Place::Outside,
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
    pub fn audible_level(&self) -> Option<u8> {
        (self.place != Place::Outside && !self.volume.muted).then_some(self.volume.level)
    }

    fn position(&self) -> Option<Position> {
        match self.place {
            Place::Table => Some(TABLE),
            Place::Hall => Some(HALL),
            Place::Outside | Place::Covered => None,
        }
    }

    fn open(&self) -> bool {
        self.over.is_some() || self.held.is_some()
    }

    fn take(&mut self, input: &PointerInput, window: &Window, now: Duration) -> bool {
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
}

/// A pointer moving elsewhere need not repaint the horn.
pub fn takes(
    horn: &mut ResMut<Horn>,
    input: &PointerInput,
    window: &Window,
    now: Duration,
) -> bool {
    let over = horn.over;
    let taken = horn.bypass_change_detection().take(input, window, now);
    if taken || horn.over != over {
        horn.set_changed();
    }
    taken
}

/// Save once on release, even if the window closes before the button comes up.
/// A later adjustment or exit can retry a write that did not go through.
pub fn keep(mut horn: ResMut<Horn>, table: Res<Table>) {
    if horn.volume == horn.kept || (!table.left && (horn.held.is_some() || !horn.is_changed())) {
        return;
    }
    if let Some(folder) = &horn.folder {
        let state = if horn.volume.muted { "muted" } else { "on" };
        let note = format!("{} {state}\n", horn.volume.level);
        if folder.keep_volume(&note).is_ok() {
            horn.bypass_change_detection().kept = horn.volume;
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
        // A second window can wait outside for the entire previous evening.
        // Read only once this window has the turn, before starting its sound.
        if place == Place::Hall && horn.place == Place::Outside {
            horn.folder = table.hall().and_then(|hall| hall.folder()).cloned();
            if let Some(volume) = horn.folder.as_ref().and_then(Volume::read) {
                horn.volume = volume;
                horn.kept = volume;
                horn.motion = Motion::new(volume);
            }
        }
        horn.place = place;
        horn.held = None;
        horn.over = None;
        horn.notches = 0.;
    }
    if !horn.is_changed() && !horn.moving {
        return;
    }
    let horn = horn.bypass_change_detection();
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
        paintings.draw(parent, horn, pos, now);
    });
}

#[derive(Resource)]
pub struct Paintings {
    horn: Handle<Image>,
    under_horn: Handle<Image>,
    sock: Handle<Image>,
    waves: [Carving; 3],
}

struct Carving {
    name: &'static str,
    folded: f32,
    height: f32,
    original: Vec2,
    wood: Handle<Image>,
    pale: Handle<Image>,
    gold: Handle<Image>,
    shadow: Handle<Image>,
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
        macro_rules! wave {
            ($name:literal, $left:literal, $height:literal) => {{
                let wood = piece!(concat!("wave-", $name, "-wood"));
                let picture = images.get(&wood).expect("a painted wave");
                Carving {
                    name: concat!($name, " wave"),
                    folded: $left,
                    height: $height as f32,
                    original: picture.size().as_vec2(),
                    shadow: images.add(art::shadow(picture, $height, 2)),
                    wood,
                    pale: piece!(concat!("wave-", $name, "-wood-hall")),
                    gold: piece!(concat!("wave-", $name, "-gold")),
                }
            }};
        }
        let horn = piece!("horn");
        let picture = images.get(&horn).expect("the painted horn");
        Self {
            under_horn: images.add(art::shadow(picture, 66, 5)),
            horn,
            sock: piece!("sock"),
            waves: [
                wave!("small", 97., 36),
                wave!("middle", 113., 56),
                wave!("large", 130., 78),
            ],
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
        for (i, carving) in self.waves.iter().enumerate() {
            let wood = if horn.place == Place::Hall {
                &carving.pale
            } else {
                &carving.wood
            };
            let folded = carving.folded;
            let (out, scale, fraction) =
                horn.motion.waves[i].shape(now, pos.open[i] - folded, pos.scale);
            let left = x + folded + out;
            let height = carving.height * scale;
            let original = carving.original;
            let width = height * original.x / original.y;
            let shadow = Rect::from_center_size(
                Vec2::new(left + width / 2., y + 3.),
                Vec2::new(width, height),
            )
            .inflate(6. * scale);
            parent.spawn(pictured(covering(shadow), carving.shadow.clone()));
            let wave = at(left, y - height / 2., width, height);
            parent.spawn((pictured(wave, wood.clone()), Control(carving.name)));
            if fraction > 0. {
                let gold = height * fraction;
                let top = original.y * (1. - fraction) / 2.;
                let mut image = ImageNode::new(carving.gold.clone());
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
