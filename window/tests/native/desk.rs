//! What a test does at the real window: open the real program on an X11 display of its own, find
//! its window, read what it shows and use the mouse and the keyboard. It knows nothing of poker.
//!
//! What is on show comes from two places that check each other: the program's own report of its
//! words and controls with their rectangles, and the pixels that the X server holds.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use image::RgbImage;
use unfolded_dev_tools::window_capture;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::damage::{ConnectionExt as _, Damage, NotifyEvent, ReportLevel};
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt, EventMask, MapState, Window,
};
use x11rb::rust_connection::RustConnection;

/// How long the window may take to open, or to show what was asked of it. On a clock that the test
/// moves, [`Desk::watch_for_one_of`] also lets no more time than this pass before it gives up.
const PATIENCE: Duration = Duration::from_secs(90);

/// How often the test looks whether what it waits for has come.
const EVERY: Duration = Duration::from_millis(5);

/// How long it waits before it reads the pixels again, when they did not show what they should.
const AGAIN: Duration = Duration::from_millis(500);

/// A little longer than the window takes no press after another scene has come up. A hand is slower
/// than that, and a test is not.
pub const NEW_SCENE: Duration = Duration::from_millis(450);

/// Says where programs keep the user's data.
const DATA: &str = "XDG_DATA_HOME";

/// By how many pixels the window is narrower and taller at first. The display has room for that. It
/// has to be more than the driver adds to the rows of a picture, which it rounds up: a window 3064
/// wide had pictures 3072 wide.
const ASIDE: u16 = 256;

/// The size of the window, and how many of its pixels in a row make one of the still's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: u16,
    pub height: u16,
    pub scale: u32,
}

/// The chosen still's own size.
pub const STILLS: Size = Size {
    width: 3072,
    height: 1728,
    scale: 1,
};

/// The owner's display.
pub const OWNERS: Size = Size {
    width: 6144,
    height: 3456,
    scale: 2,
};

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}-at-{}", self.width, self.height, self.scale)
    }
}

/// A rectangle in the window's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Area {
    /// Whether `other` lies in this one, give or take a pixel of rounding.
    fn holds(&self, other: &Area) -> bool {
        other.x >= self.x - 1.0
            && other.y >= self.y - 1.0
            && other.x + other.width <= self.x + self.width + 1.0
            && other.y + other.height <= self.y + self.height + 1.0
    }

    fn middle(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    fn starts_in(&self, other: &Area) -> bool {
        let start = Area {
            x: self.x + 1.0,
            y: self.middle().1,
            width: 1.0,
            height: 1.0,
        };
        other.holds(&start)
    }

    fn has_middle_of(&self, other: &Area) -> bool {
        let (x, y) = other.middle();
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    /// Whether the two overlap by more than the pixels that round them.
    fn meets(&self, other: &Area) -> bool {
        let across = (self.x + self.width).min(other.x + other.width) - self.x.max(other.x);
        let down = (self.y + self.height).min(other.y + other.height) - self.y.max(other.y);
        across > 2.0 && down > 2.0
    }

    /// Every pixel of `frame` in this area.
    fn pixels(&self, frame: &RgbImage) -> impl Iterator<Item = (u32, u32)> + use<> {
        let (left, top) = (self.x.max(0.0) as u32, self.y.max(0.0) as u32);
        let right = ((self.x + self.width) as u32).min(frame.width());
        let bottom = ((self.y + self.height) as u32).min(frame.height());
        assert!(
            left < right && top < bottom,
            "{self:?} is outside the frame"
        );
        (top..bottom).flat_map(move |y| (left..right).map(move |x| (x, y)))
    }
}

/// One line of the program's report.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    kind: String,
    area: Area,
    words: String,
}

/// What the window showed at one time.
pub struct Screen {
    pub frame: RgbImage,
    controls: Vec<Shown>,
    /// Lines of words, and what stands in a field.
    lines: Vec<Shown>,
    size: Size,
}

impl Screen {
    pub fn words(&self) -> Vec<&str> {
        self.lines.iter().map(|it| it.words.as_str()).collect()
    }

    /// Fails unless a line on show contains `words`.
    pub fn expect(&self, words: &str) -> &Self {
        let found = self.words().iter().any(|line| line.contains(words));
        assert!(found, "{words:?} is not in {:#?}", self.words());
        self
    }

    /// Fails if a line on show contains `words`.
    pub fn expect_no(&self, words: &str) -> &Self {
        let found = self.words().iter().any(|line| line.contains(words));
        assert!(!found, "{words:?} is in {:#?}", self.words());
        self
    }

    /// The control, or named part of the window, if it is on show.
    pub fn control(&self, name: &str) -> Option<Area> {
        let mut controls = self.controls.iter();
        controls.find(|it| it.words == name).map(|it| it.area)
    }

    /// Where the first line on show that contains `words` is.
    pub fn line(&self, words: &str) -> Area {
        let line = self.lines.iter().find(|it| it.words.contains(words));
        let line = line.unwrap_or_else(|| panic!("{words:?} is not in {:#?}", self.words()));
        line.area
    }

    pub fn area_of(&self, name: &str) -> Area {
        let area = self.control(name);
        area.unwrap_or_else(|| panic!("{name:?} is not in {:#?}", self.controls))
    }

    /// The words inside a control or named part.
    pub fn words_in(&self, name: &str) -> String {
        let area = self.area_of(name);
        let inside = self.lines.iter().filter(|it| area.holds(&it.area));
        let inside: Vec<&str> = inside.map(|it| it.words.as_str()).collect();
        inside.join(" ")
    }

    /// What stands typed in a field, which is empty when only its prompt shows.
    pub fn typed_in(&self, name: &str) -> String {
        let area = self.area_of(name);
        let typed = self.lines.iter().filter(|it| it.kind == "field");
        let inside: Vec<&str> = typed
            .filter(|it| area.holds(&it.area))
            .map(|it| it.words.as_str())
            .collect();
        inside.join(" ")
    }

    /// A rectangle of the chosen still, in this window's pixels.
    pub fn still(&self, x: f32, y: f32, width: f32, height: f32) -> Area {
        let scale = self.size.scale as f32;
        Area {
            x: x * scale,
            y: y * scale,
            width: width * scale,
            height: height * scale,
        }
    }

    /// The part of `area`, from 0 to 1, that differs from the same area `before`.
    pub fn changed(&self, before: &Screen, area: Area) -> f32 {
        differing(&self.frame, &before.frame, area, 8)
    }

    /// The part of a rectangle of the chosen still that this window draws otherwise. Several
    /// pixels of the window that stand for one of the still's are averaged first.
    pub fn unlike(&self, still: &RgbImage, (x, y, width, height): (f32, f32, f32, f32)) -> f32 {
        let area = Area {
            x,
            y,
            width,
            height,
        };
        let scale = self.size.scale;
        let smaller = RgbImage::from_fn(still.width(), still.height(), |x, y| {
            let block = (0..scale).flat_map(|down| (0..scale).map(move |right| (right, down)));
            let mut sum = [0; 3];
            for (right, down) in block {
                let pixel = self.frame.get_pixel(x * scale + right, y * scale + down);
                for (sum, channel) in sum.iter_mut().zip(pixel.0) {
                    *sum += u32::from(channel);
                }
            }
            image::Rgb(sum.map(|sum| (sum / (scale * scale)) as u8))
        });
        differing(&smaller, still, area, 40)
    }

    /// Everything on show can be there to be read: fails unless each line of words is inside the
    /// window, stays inside the control it starts in and meets no other line. Gives the first
    /// line with nothing drawn in its place, which the window may still be about to draw.
    fn check_words(&self) -> Option<&str> {
        let window = self.still(0.0, 0.0, 3072.0, 1728.0);
        // The veil of an open sheet dims what is beside it on purpose.
        let sheet = self.control("help sheet");
        let behind = |area: &Area| sheet.is_some_and(|sheet| !sheet.has_middle_of(area));
        // The public history and Table Talk scroll, so an entry can be cut by its panel's edge.
        let panels = [self.control("history"), self.control("table talk")];
        // Help's column scrolls too, and so do why the pots went where they did and how the hand
        // came out. Only a line that an edge cuts is spared, as what is cut is reported by its
        // visible part, so every whole line there is still checked.
        // The texts of the hall scroll in the same way.
        let columns = [
            "your hand in help",
            "settled",
            "result",
            "introduction",
            "what leaves",
            "absence",
        ];
        let columns = columns.map(|it| self.control(it));
        let cut = |line: &Shown| {
            columns.iter().flatten().any(|it| {
                let (top, foot) = (line.area.y, line.area.y + line.area.height);
                line.area.starts_in(it) && (top <= it.y + 1.0 || foot >= it.y + it.height - 1.0)
            })
        };
        let scrolls =
            |line: &Shown| panels.iter().flatten().any(|it| line.area.starts_in(it)) || cut(line);
        // Two controls or named parts lie apart, or one of them wholly in the other.
        for (index, one) in self.controls.iter().enumerate() {
            for other in &self.controls[index + 1..] {
                if behind(&one.area) || behind(&other.area) {
                    continue;
                }
                let apart = !one.area.meets(&other.area);
                let nested = one.area.holds(&other.area) || other.area.holds(&one.area);
                let (one, other) = (&one.words, &other.words);
                assert!(apart || nested, "{one:?} and {other:?} overlap");
            }
        }
        let lines = &self.lines;
        assert!(!lines.is_empty(), "the window shows no words");
        let mut undrawn = None;
        for (index, line) in lines.iter().enumerate() {
            let words = &line.words;
            assert!(window.holds(&line.area), "{words:?} leaves the window");
            if scrolls(line) || words.is_empty() {
                continue;
            }
            for control in &self.controls {
                // Nothing written crosses the edge of a control, and so nothing covers one.
                let leaves = !behind(&line.area)
                    && !behind(&control.area)
                    && line.area.meets(&control.area)
                    && !control.area.holds(&line.area);
                assert!(!leaves, "{words:?} leaves {:?}", control.words);
            }
            for other in &lines[index + 1..] {
                if scrolls(other) {
                    continue;
                }
                let meet = line.area.starts_in(&other.area) || other.area.starts_in(&line.area);
                let (one, two) = (line.area, other.area);
                assert!(
                    !meet,
                    "{words:?} at {one:?} meets {:?} at {two:?}",
                    other.words
                );
            }
            if sheet.is_some_and(|sheet| !sheet.holds(&line.area)) {
                continue;
            }
            let mut pixels = line.area.pixels(&self.frame);
            let ground = pixels.next().map(|(x, y)| *self.frame.get_pixel(x, y));
            let ground = ground.expect("a pixel");
            let drawn = pixels.any(|(x, y)| far(*self.frame.get_pixel(x, y), ground, 40));
            if !drawn {
                undrawn.get_or_insert(words.as_str());
            }
        }
        undrawn
    }
}

fn far(one: image::Rgb<u8>, other: image::Rgb<u8>, allowed: u8) -> bool {
    let mut channels = one.0.into_iter().zip(other.0);
    channels.any(|(one, other)| one.abs_diff(other) > allowed)
}

fn differing(one: &RgbImage, other: &RgbImage, area: Area, allowed: u8) -> f32 {
    let (mut all, mut differ) = (0, 0);
    for (x, y) in area.pixels(one) {
        all += 1;
        differ += u32::from(far(*one.get_pixel(x, y), *other.get_pixel(x, y), allowed));
    }
    differ as f32 / all as f32
}

/// Holds, until this run ends, a lock that every native run on the machine shares. Two runs side
/// by side can exhaust the memory they share: on 2026-12-21 four windows at the owner's size
/// beside a build did, and the whole session was stopped. A second run waits here and says why.
/// `take_native_turn` in `scripts/lib/run.sh` takes the same lock for the scripts that start this
/// test, and says so. It names who else on the machine takes it.
fn one_run_at_a_time() {
    static HELD: OnceLock<File> = OnceLock::new();
    if std::env::var_os("POKER_WINDOW_TURN_HELD").is_some() {
        return;
    }
    HELD.get_or_init(|| {
        let folder = std::env::var_os("XDG_RUNTIME_DIR").map_or("/tmp".into(), PathBuf::from);
        let path = folder.join("poker-window-native.lock");
        let opened = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path);
        let file = opened.unwrap_or_else(|error| panic!("open {}: {error}", path.display()));
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                eprintln!(
                    "another native run holds {}: waiting for it",
                    path.display()
                );
                let locked = file.lock();
                locked.unwrap_or_else(|error| panic!("lock {}: {error}", path.display()));
            }
            Err(TryLockError::Error(error)) => panic!("lock {}: {error}", path.display()),
        }
        file
    });
}

/// An X server without a screen, for one window. Every journey has one to itself, so that a
/// click or a key of one never reaches the window of another.
struct Server {
    xvfb: Child,
    /// The display's name, such as `:99`.
    name: String,
}

impl Server {
    fn start(size: Size) -> Self {
        let screen = format!("{}x{}x24", size.width, size.height + ASIDE);
        // The server picks a free number and writes it. It stays when its last client leaves.
        let xvfb = Command::new("Xvfb")
            .args(["-displayfd", "1", "-screen", "0", &screen])
            .args(["-noreset", "-nolisten", "tcp"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut xvfb = xvfb.unwrap_or_else(|error| panic!("install Xvfb: {error}"));
        let mut number = String::new();
        let written = xvfb.stdout.take().expect("the server's output");
        let read = BufReader::new(written).read_line(&mut number);
        let mut server = Server {
            xvfb,
            name: format!(":{}", number.trim()),
        };
        if read.is_err() || number.trim().is_empty() {
            panic!("Xvfb opens no display: {:?}", server.xvfb.wait());
        }
        server
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.xvfb.kill();
        let _ = self.xvfb.wait();
    }
}

/// Puts the dead accent on a key that has nothing on it. The display's keyboard has no such key,
/// and xdotool would then change the key map for each tap and change it back. A program that is
/// held up meanwhile learns of the change too late, and takes the accent for a key without a
/// meaning.
fn give_the_dead_key_a_place(display: &RustConnection) {
    const DEAD_ACUTE: u32 = 0xfe51;
    let (first, last) = (display.setup().min_keycode, display.setup().max_keycode);
    let map = display.get_keyboard_mapping(first, last - first + 1);
    let map = map.expect("the display").reply().expect("the key map");
    let mut keys = map.keysyms.chunks(map.keysyms_per_keycode.into());
    let free = keys.position(|key| key.iter().all(|it| *it == 0));
    let free = first + free.expect("a key with nothing on it") as u8;
    let changed = display.change_keyboard_mapping(1, free, 1, &[DEAD_ACUTE]);
    let changed = changed.expect("the display").check();
    changed.expect("the key takes the accent");
}

/// The pictures that have reached the X server since the window was last resized, by the server's
/// own word. The driver sends a picture in pieces, from the top down.
#[derive(Clone, Copy, Debug, Default)]
struct Arrived {
    /// What the server calls this watch over the window.
    watch: Damage,
    /// The window's size, and so the corner where the last piece of a picture ends.
    corner: (u16, u16),
    pictures: u32,
}

/// What a hand does at once: a click on a named part of the window, a tap of a single key, by
/// xdotool's name for it, or a text that it types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Click(&'static str),
    Tap(&'static str),
    Type(&'static str),
}

/// The program at work, with its window open.
pub struct Desk {
    /// The connection closes before its server does.
    display: RustConnection,
    server: Server,
    program: RefCell<Child>,
    window: Window,
    size: Size,
    folder: PathBuf,
    journey: &'static str,
    kept: u32,
    started: Instant,
    arrived: Cell<Arrived>,
}

impl Desk {
    /// Opens the program that the owner plays.
    pub fn open(journey: &'static str, size: Size) -> Self {
        let program = Command::new(env!("CARGO_BIN_EXE_poker-window"));
        Desk::with(program, journey, size)
    }

    /// Opens the same window on another table of `other_tables.rs`.
    pub fn open_on(table: &str, journey: &'static str, size: Size) -> Self {
        let mut program = Command::new(env!("CARGO_BIN_EXE_other-tables"));
        program.arg(table);
        Desk::with(program, journey, size)
    }

    /// The same, where the club keeps its files in the folder of another window.
    pub fn open_beside(other: &Desk, table: &str, journey: &'static str) -> Self {
        let mut program = Command::new(env!("CARGO_BIN_EXE_other-tables"));
        program.arg(table).env(DATA, other.kept_in());
        Desk::with(program, journey, other.size)
    }

    /// Where the club keeps the owner's files, in this test.
    pub fn kept_in(&self) -> PathBuf {
        self.folder.join("data")
    }

    /// Opens the evening with scripted members, a program of a package of its own. Cargo builds
    /// only the programs of this package for the test, so `scripts/check-window` has built that
    /// one beside them.
    pub fn open_scripted(journey: &'static str, size: Size) -> Self {
        let ours = Path::new(env!("CARGO_BIN_EXE_poker-window"));
        let program = ours.with_file_name("scripted-evening");
        assert!(program.exists(), "build the package scripted-evening first");
        Desk::with(Command::new(program), journey, size)
    }

    /// Starts `program` from a folder outside the checkout, on a display of its own, and makes
    /// sure of its window: that it is this program's, with the right title, size and scale, and
    /// has the keyboard.
    fn with(mut program: Command, journey: &'static str, size: Size) -> Self {
        one_run_at_a_time();
        let started = Instant::now();
        let server = Server::start(size);
        let connected = x11rb::connect(Some(&server.name));
        let (display, _) = connected.expect("the X11 display answers");
        give_the_dead_key_a_place(&display);
        let folder = format!(
            "poker-window-{}-{journey}-{size}{}",
            std::process::id(),
            server.name
        );
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&folder).expect("a folder for the report");
        let log = std::fs::File::create(folder.join("log")).expect("a file for the log");
        // The owner's own files are never read or written by a test.
        if !program.get_envs().any(|(name, _)| name == DATA) {
            program.env(DATA, folder.join("data"));
        }
        let program = program
            .current_dir(&folder)
            .args(["--report", "report"])
            .env("DISPLAY", &server.name)
            .env_remove("WAYLAND_DISPLAY")
            .env("WINIT_X11_SCALE_FACTOR", size.scale.to_string())
            .stdin(Stdio::piped())
            .stdout(log.try_clone().expect("the log"))
            .stderr(log)
            .spawn()
            .expect("the program starts");
        let mut desk = Desk {
            display,
            server,
            program: RefCell::new(program),
            window: 0,
            size,
            folder,
            journey,
            kept: 0,
            started,
            arrived: Cell::default(),
        };
        let no_window = || format!("no window: {}", desk.log());
        desk.window = desk.wait_for(started, || desk.own_window(), no_window);
        assert_eq!(desk.title(), "The Side Pot", "the window's title");
        let watched = desk.display.damage_query_version(1, 1);
        let watched = watched.expect("the display").reply();
        watched.expect("the server tells what is drawn");
        // The program asks for the full screen. No window manager runs on the display to grant
        // it, so the test gives the window its size instead.
        //
        // A picture counts when its last piece ends at the window's bottom right corner. Just after
        // a resize one can still come at the size from before. The server cuts it to the new size,
        // so one that is as large in both directions would end at that corner too, and count. That
        // is why the window is first narrower and taller. Pictures at the size that the program
        // opened with do not reach down to that corner. Those at this first size do not reach
        // across to the last one.
        desk.resize(size.width - ASIDE, size.height + ASIDE);
        let drawn = || (desk.arrived() > 0).then_some(());
        desk.wait_for(started, drawn, || {
            format!("never drawn: {}", desk.progress())
        });
        desk.resize(size.width, size.height);
        desk.focus();
        desk.look();
        println!("{journey}: {size}, drawn by {}", desk.adapter());
        desk
    }

    /// Gives the window a size, and starts to count its pictures of that size from none. The window
    /// numbers them afresh too.
    fn resize(&self, width: u16, height: u16) {
        let (display, window) = (&self.display, self.window);
        let place = ConfigureWindowAux::new().x(0).y(0);
        let place = place.width(u32::from(width)).height(u32::from(height));
        let watch = display.generate_id().expect("a new name");
        // While the test holds the server, the window can neither learn of its new size nor send a
        // picture. So the watch misses none of this size. A new watch first tells of the whole
        // window, as if a picture had come. That word is dropped before the server goes on.
        display.grab_server().expect("the display");
        let placed = display.configure_window(window, &place);
        placed.expect("the display").check().expect("its size");
        let watched = display.damage_create(watch, window, ReportLevel::RAW_RECTANGLES);
        let watched = watched.expect("the display").check();
        watched.expect("the window is watched");
        while display.poll_for_event().expect("the display").is_some() {}
        let freed = display.ungrab_server().expect("the display");
        freed.check().expect("the server is free again");
        self.arrived.set(Arrived {
            watch,
            corner: (width, height),
            pictures: 0,
        });
    }

    /// Waits until the window draws nothing more, and says how many pictures have come by then. The
    /// last one can come twice: the window draws once more when it sets how long it sleeps.
    pub fn asleep(&mut self) -> u32 {
        let started = Instant::now();
        let mut pictures = self.arrived();
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let now = self.arrived();
            if now == pictures {
                return now;
            }
            assert!(started.elapsed() < Duration::from_secs(5), "it draws on");
            pictures = now;
        }
    }

    /// How many pictures of its size have reached the server by now.
    fn arrived(&self) -> u32 {
        // The server answers in order, so its answer comes after word of all that it did before.
        let answer = self.display.get_input_focus().expect("the display");
        answer.reply().expect("an answer");
        let mut arrived = self.arrived.get();
        while let Some(event) = self.display.poll_for_event().expect("the display") {
            if let Event::DamageNotify(NotifyEvent { damage, area, .. }) = event
                && damage == arrived.watch
            {
                let end = |from: i16, long: u16| i32::from(from) + i32::from(long);
                let corner = (end(area.x, area.width), end(area.y, area.height));
                let last = corner == (arrived.corner.0.into(), arrived.corner.1.into());
                arrived.pictures += u32::from(last);
            }
        }
        self.arrived.set(arrived);
        arrived.pictures
    }

    /// The program's mapped window, by the process that owns it.
    fn own_window(&self) -> Option<Window> {
        let owner = self.atom("_NET_WM_PID");
        let roots = self.display.setup().roots.iter();
        let mut windows: Vec<Window> = roots.map(|screen| screen.root).collect();
        while let Some(window) = windows.pop() {
            let Ok(tree) = self.display.query_tree(window).ok()?.reply() else {
                continue;
            };
            for child in tree.children {
                let pid = self.property(child, owner, AtomEnum::CARDINAL.into());
                let pid = pid.try_into().map(u32::from_ne_bytes);
                let attributes = self.display.get_window_attributes(child).ok()?.reply();
                let mapped = attributes.is_ok_and(|it| it.map_state == MapState::VIEWABLE);
                if mapped && pid == Ok(self.program.borrow().id()) {
                    return Some(child);
                }
                windows.push(child);
            }
        }
        None
    }

    fn atom(&self, name: &str) -> u32 {
        let atom = self.display.intern_atom(false, name.as_bytes());
        atom.expect("the display").reply().expect("an atom").atom
    }

    /// A window's property, empty when it has none or the window has gone.
    fn property(&self, window: Window, name: u32, kind: u32) -> Vec<u8> {
        let property = self
            .display
            .get_property(false, window, name, kind, 0, 1024);
        let property = property.expect("the display").reply();
        property.map(|it| it.value).unwrap_or_default()
    }

    fn title(&self) -> String {
        let (name, kind) = (self.atom("_NET_WM_NAME"), self.atom("UTF8_STRING"));
        String::from_utf8(self.property(self.window, name, kind)).expect("a title in UTF-8")
    }

    /// Gives the window the keyboard, as clicking on it does under a window manager, and fails
    /// unless it has it.
    pub fn focus(&self) {
        self.xdotool(&["windowfocus", "--sync", &self.window.to_string()]);
        let focus = self.display.get_input_focus().expect("the display");
        let focus = focus.reply().expect("the focus").focus;
        assert_eq!(focus, self.window, "the window has the keyboard");
        self.keyboard_is("here");
    }

    /// Waits until the window knows where the keyboard is, in the words of its report.
    fn keyboard_is(&self, place: &str) {
        self.until(&format!("the keyboard is {place}"), |report| {
            said(report, "keyboard").is_some_and(|it| it.words == place)
        });
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.folder.join("log")).unwrap_or_default()
    }

    /// What drew the window, from the program's own log.
    fn adapter(&self) -> String {
        let log = self.log();
        let name = log.split("AdapterInfo { name: \"").nth(1);
        let name = name.and_then(|it| it.split('"').next());
        name.expect("the log names what draws").to_owned()
    }

    fn geometry(&self) -> (u16, u16) {
        let geometry = window_capture::geometry(&self.display, self.window);
        geometry.expect("the window's bounds").size
    }

    fn frame(&self) -> RgbImage {
        let size = self.geometry();
        assert_eq!(size, (self.size.width, self.size.height), "its size");
        let frame = window_capture::capture(&self.display, self.window, size.0, size.1);
        let frame = frame.expect("the window's pixels");
        let (width, height) = (frame.width().into(), frame.height().into());
        RgbImage::from_raw(width, height, frame.into_rgb()).expect("a whole frame")
    }

    /// A report of the program as it stands: `report` is of the last layout, and `report.drawn` of
    /// the last one whose picture is drawn. Each is empty until there is one.
    fn read(&self, report: &str) -> String {
        std::fs::read_to_string(self.folder.join(report)).unwrap_or_default()
    }

    /// The report that is drawn, and the numbers of the pictures that show it, counted since the
    /// window was last resized.
    fn drawn(&self) -> Option<(RangeInclusive<u32>, String)> {
        let drawn = self.read("report.drawn");
        let (pictures, report) = drawn.split_once('\n')?;
        let pictures = reported(pictures).words;
        let (first, last) = pictures.split_once(" to ").expect("the pictures");
        let number = |it: &str| it.parse().expect("the number of a picture");
        Some((number(first)..=number(last), report.to_owned()))
    }

    /// Looks again and again until `look` finds something. Fails with `missing` when that has
    /// taken too long since `started`, and at once when the program has ended.
    fn wait_for<T>(
        &self,
        started: Instant,
        look: impl Fn() -> Option<T>,
        missing: impl Fn() -> String,
    ) -> T {
        loop {
            // Asked before the look, so that what the program did last still counts.
            let ended = self.program.borrow_mut().try_wait();
            if let Some(found) = look() {
                return found;
            }
            if let Some(ended) = ended.expect("the program's state") {
                panic!("the program ended, {ended}");
            }
            assert!(started.elapsed() < PATIENCE, "{}", missing());
            std::thread::sleep(EVERY);
        }
    }

    /// How the program ended, if it did. A click on a window that is gone can fail a moment before
    /// its program has ended, so this gives it a second.
    fn has_ended(&mut self) -> Option<ExitStatus> {
        let asked = Instant::now();
        loop {
            let ended = self.program.get_mut().try_wait().ok().flatten();
            if ended.is_some() || asked.elapsed() > Duration::from_secs(1) {
                return ended;
            }
            std::thread::sleep(EVERY);
        }
    }

    /// Waits until the window's report is as `so` wants it.
    fn until(&self, what: &str, so: impl Fn(&str) -> bool) {
        self.wait_for(
            Instant::now(),
            || so(&self.read("report")).then_some(()),
            || format!("not yet: {what}: {}", self.read("report")),
        );
    }

    /// What the window shows once all that it has handled is drawn. While a reported word has no
    /// pixels, this looks again, and fails by that word's name in the end (#52).
    pub fn look(&mut self) -> Screen {
        let started = Instant::now();
        loop {
            let screen = self.settled();
            let Some(undrawn) = screen.check_words() else {
                return screen;
            };
            assert!(started.elapsed() < PATIENCE, "{undrawn:?} is not drawn");
            std::thread::sleep(AGAIN);
        }
    }

    /// Lets so much time pass, on whichever clock the window goes by. One that the test moves goes
    /// from each event to the next, as time does.
    pub fn let_pass(&mut self, time: Duration) {
        let Some(clock) = self.clock() else {
            return std::thread::sleep(time);
        };
        let (mut now, mut next) = clock;
        let end = now + time;
        while now < end {
            (now, next) = self.move_to(next.map_or(end, |next| next.min(end)));
        }
    }

    /// When the evening goes on by itself next. Only a clock that the test moves tells that.
    pub fn next_event(&self) -> Option<Duration> {
        let (_, next) = self.clock().expect("a clock that the test moves");
        next
    }

    /// The time on the clock that the test moves, and that of the next event, once the window has
    /// drawn all that it has handled. There is no such clock where the machine's own counts.
    fn clock(&self) -> Option<(Duration, Option<Duration>)> {
        clock(&self.drawn_by_now())
    }

    /// Moves that clock, and waits until the window has drawn what is on show by then.
    fn move_to(&self, time: Duration) -> (Duration, Option<Duration>) {
        let mut program = self.program.borrow_mut();
        let told = program.stdin.as_mut().expect("the way to tell the program");
        writeln!(told, "{}", time.as_millis()).expect("the program listens");
        drop(program);
        let there = || {
            let (now, next) = clock(&self.on_the_server()?)?;
            (now == time && next.is_none_or(|next| next > now)).then_some((now, next))
        };
        self.wait_for(Instant::now(), there, || {
            format!(
                "the window does not get to {time:?}: {}",
                self.read("report")
            )
        })
    }

    /// The last report, once its picture is on the server.
    fn drawn_by_now(&self) -> String {
        let never = || format!("it never settles: {}", self.progress());
        self.wait_for(Instant::now(), || self.on_the_server(), never)
    }

    /// Sends the window no input and waits until it shows these words by itself. A clock that the
    /// test moves goes from event to event until then, so what is looked for cannot be over before
    /// the test has seen it.
    pub fn watch_for(&mut self, words: &str) -> Screen {
        self.watch_for_one_of(&[words])
    }

    pub fn watch_for_one_of(&mut self, those: &[&str]) -> Screen {
        let shows = |shown: &str| those.iter().any(|words| shown.contains(words));
        if let Some((start, mut next)) = self.clock() {
            loop {
                let report = self.drawn_by_now();
                let mut lines = report.lines().map(reported);
                if lines.any(|it| it.kind != "control" && shows(&it.words)) {
                    break;
                }
                let due = next.unwrap_or_else(|| {
                    panic!("none of {those:?} came, and nothing is due any more: {report}")
                });
                let passed = due - start;
                assert!(
                    passed < PATIENCE,
                    "none of {those:?} came in {passed:?}: {report}"
                );
                (_, next) = self.move_to(due);
            }
        }
        let started = Instant::now();
        loop {
            self.wait_for(
                started,
                || shows(&self.read("report")).then_some(()),
                || format!("none of {those:?} ever came: {}", self.read("report")),
            );
            let screen = self.look();
            if screen.words().into_iter().any(shows) {
                return screen;
            }
        }
    }

    /// The report of the last layout, once a picture that shows it is whole on the server. A
    /// picture that only stays the same can be one from before the report, for as long as the
    /// window or the server is held up (#52). More pictures of the same report may be on their way,
    /// because each repeat of a held key has the window draw again.
    fn on_the_server(&self) -> Option<String> {
        let (pictures, drawn) = self.drawn()?;
        let there = pictures.contains(&self.arrived()) && drawn == self.read("report");
        there.then_some(drawn)
    }

    /// How far the pictures have come, for a wait that ends in vain.
    fn progress(&self) -> String {
        let (there, drawn, log) = (self.arrived.get().pictures, self.drawn(), self.log());
        format!(
            "{there} pictures are on the server, the window tells of {drawn:?}, its log:\n{log}"
        )
    }

    /// The report and its picture, once that is on the server.
    fn settled(&self) -> Screen {
        let whole = || {
            let report = self.on_the_server()?;
            let frame = self.frame();
            let blank = frame.pixels().all(|it| it == frame.get_pixel(0, 0));
            // The window reported nothing new while the test read the pixels. A picture of the
            // same report may have come, for each repeat of a held key, and is the same.
            let still = !blank && self.on_the_server().as_ref() == Some(&report);
            still.then_some((report, frame))
        };
        let never = || format!("it never settles: {}", self.progress());
        let (report, frame) = self.wait_for(Instant::now(), whole, never);
        let (mut controls, mut lines) = (Vec::new(), Vec::new());
        let mut window = None;
        for shown in report.lines().map(reported) {
            match shown.kind.as_str() {
                "window" => window = Some(shown),
                "control" => controls.push(shown),
                "change" | "inputs" | "pointer" | "keyboard" | "clock" | "next" => {}
                _ => lines.push(shown),
            }
        }
        let scale = window.expect("the report names the window's scale").words;
        assert_eq!(scale, self.size.scale.to_string(), "the window's scale");
        Screen {
            frame,
            controls,
            lines,
            size: self.size,
        }
    }

    /// Clicks a control, as often as `times`, as a hand does: resting on it, pressing and letting
    /// go. The window handles each press before the button is let go, so the two never share a
    /// frame by chance, and each click before the next, so a second click meets what the first one
    /// drew. The window takes quicker clicks too: [`Self::held_up`] sends whole ones in one frame.
    pub fn click(&mut self, screen: &Screen, name: &str, times: u32) {
        self.approach(screen, name);
        for _ in 0..times {
            self.handled(1, || self.xdotool(&["mousedown", "1"]));
            self.handled(1, || self.xdotool(&["mouseup", "1"]));
        }
    }

    /// Sends the window so many `inputs` by `send`, and waits until it has handled them all, by
    /// its report. The pixels cannot tell: at the end of a panel a turn of the wheel rightly
    /// changes nothing on show, a press on a button can show nothing before its release, and a
    /// number shows digit by digit (#52).
    fn handled(&self, inputs: u32, send: impl FnOnce()) {
        let count = |report: &str| -> u32 {
            let inputs = said(report, "inputs").expect("the report counts the input");
            inputs.words.parse().expect("a number of inputs")
        };
        let all = count(&self.read("report")) + inputs;
        send();
        let what = format!("the window has handled all {all} inputs that it was sent");
        self.until(&what, |report| count(report) >= all);
    }

    /// Moves the pointer onto the middle of a named part of the window. One that is there already
    /// stays where it is, as a hand does that presses twice in one place.
    fn approach(&self, screen: &Screen, name: &str) {
        let (x, y) = screen.area_of(name).middle();
        self.point(x, y);
    }

    /// Moves the pointer to a place, and waits until the window finds it there.
    fn point(&self, x: f32, y: f32) {
        let (x, y) = (x.trunc(), y.trunc());
        let there = |report: &str| {
            let pointer = said(report, "pointer").expect("the report finds the pointer");
            (pointer.area.x, pointer.area.y) == (x, y)
        };
        if there(&self.read("report")) {
            return;
        }
        self.move_pointer(x, y);
        self.until("the pointer is where it was sent", there);
    }

    fn move_pointer(&self, x: f32, y: f32) {
        self.xdotool(&self.moving((x, y)).each_ref().map(String::as_str));
    }

    /// What tells xdotool to move the pointer to a place in the window.
    fn moving(&self, (x, y): (f32, f32)) -> [String; 5] {
        let (across, down) = (x.trunc().to_string(), y.trunc().to_string());
        let window = self.window.to_string();
        ["mousemove".into(), "--window".into(), window, across, down]
    }

    /// Turns the mouse's wheel `times` down, or up, over a named part of the window, and gives what
    /// then shows, whether or not anything moved.
    pub fn wheel(&mut self, screen: &Screen, name: &str, down: bool, times: u32) -> Screen {
        self.approach(screen, name);
        self.turn(down, times);
        self.look()
    }

    /// The same, while the window gets no processor time for `held_up`. The pointer moves in that
    /// time too, so the window learns of the move and of every turn at once.
    pub fn wheel_held_up(
        &mut self,
        screen: &Screen,
        name: &str,
        down: bool,
        times: u32,
        held_up: Duration,
    ) -> Screen {
        self.hold_up(held_up);
        let (x, y) = screen.area_of(name).middle();
        self.move_pointer(x, y);
        self.turn(down, times);
        self.look()
    }

    /// Turns the wheel where the pointer is, `times` notches down or up. One xdotool sends them
    /// all, a millisecond apart: the window takes every notch, however many come in one of its
    /// frames. A notch to a process of its own cost Help's walks most of their time.
    fn turn(&self, down: bool, times: u32) {
        let button = if down { "5" } else { "4" };
        let repeat = times.to_string();
        // The X server of the test sends a notch as the press and the release of a button, and
        // winit passes on both.
        self.handled(2 * times, || {
            self.xdotool(&["click", "--repeat", &repeat, "--delay", "1", button]);
        });
    }

    /// Gives the window no processor time from now until `time` has passed, as a busy machine
    /// can. What is sent to it meanwhile waits for it.
    fn hold_up(&self, time: Duration) {
        let program = self.program.borrow().id().to_string();
        signal("STOP", &program);
        std::thread::spawn(move || {
            std::thread::sleep(time);
            signal("CONT", &program);
        });
    }

    /// Presses the left button at one place, moves with it held to another, and lets go there.
    pub fn drag(&mut self, screen: &Screen, from: (f32, f32), to: (f32, f32)) -> Screen {
        self.point(from.0, from.1);
        // The window has to handle the press before the pointer leaves the place.
        self.handled(1, || self.xdotool(&["mousedown", "1"]));
        let steps = 6;
        for step in 1..=steps {
            let part = step as f32 / steps as f32;
            self.point(
                from.0 + (to.0 - from.0) * part,
                from.1 + (to.1 - from.1) * part,
            );
        }
        self.handled(1, || self.xdotool(&["mouseup", "1"]));
        self.after(screen)
    }

    /// Turns the mouse's wheel up over a named part of the window, and gives what then shows,
    /// which must differ from `screen`.
    pub fn wheel_up(&mut self, screen: &Screen, name: &str, times: u32) -> Screen {
        self.approach(screen, name);
        self.turn(false, times);
        self.after(screen)
    }

    /// Presses keys, by xdotool's names for them, one after another. A name such as `shift+space`
    /// is of two.
    pub fn keys(&mut self, keys: &[&str]) {
        self.focus();
        for key in keys {
            let together = key.split('+').count() as u32;
            self.handled(together, || self.xdotool(&["key", "--delay", "60", key]));
        }
    }

    /// Sends `inputs` in their order while the window gets no processor time, as on a busy
    /// machine. It learns of all of them at once when it goes on, so they come in one of its
    /// frames. The pointer rests on the first control before that, and travels to the others in
    /// the same time.
    pub fn held_up(&mut self, screen: &Screen, inputs: &[Input]) {
        self.focus();
        let mut send: Vec<String> = vec![];
        let mut count = 0;
        let mut at = None;
        for input in inputs {
            let words = match input {
                Input::Click(control) => {
                    match at.replace(control) {
                        None => self.approach(screen, control),
                        Some(last) if last == control => {}
                        Some(_) => send.extend(self.moving(screen.area_of(control).middle())),
                    }
                    count += 2;
                    ["mousedown", "1", "mouseup", "1"].as_slice()
                }
                Input::Tap(key) => {
                    count += 1;
                    &["key", "--delay", "60", key]
                }
                Input::Type(text) => {
                    count += keys_let_go(text);
                    &["type", "--delay", "60", "--args", "1", text]
                }
            };
            send.extend(words.iter().map(|it| it.to_string()));
        }
        let send: Vec<&str> = send.iter().map(String::as_str).collect();
        let program = self.program.borrow().id().to_string();
        self.handled(count, || {
            signal("STOP", &program);
            self.xdotool(&send);
            signal("CONT", &program);
        });
    }

    /// Holds a key down, by xdotool's name for it, until [`Self::release`].
    pub fn hold(&mut self, key: &str) {
        self.focus();
        self.xdotool(&["keydown", key]);
    }

    pub fn release(&mut self, key: &str) {
        self.handled(1, || self.xdotool(&["keyup", key]));
    }

    /// Takes the keyboard from the window, as another window would.
    pub fn focus_away(&mut self) {
        let root = self.display.setup().roots[0].root;
        self.xdotool(&["windowfocus", "--sync", &root.to_string()]);
        let focus = self.display.get_input_focus().expect("the display");
        let focus = focus.reply().expect("the focus").focus;
        assert_ne!(focus, self.window, "the window has lost the keyboard");
        self.keyboard_is("elsewhere");
    }

    /// Types `text` where the keyboard is, with no click first.
    pub fn type_text(&mut self, text: &str) {
        self.handled(keys_let_go(text), || {
            self.xdotool(&["type", "--delay", "60", "--", text]);
        });
    }

    /// Clicks into a field and types `text` in place of what it holds, which is 9 characters at
    /// most. It types only once the field shows empty. At the owner's size the click can put the
    /// caret where it landed after End has gone to the end, and the deletions then leave what
    /// stood after it ("999" of "999999999"), so they are sent again until nothing is left.
    pub fn type_into(&mut self, screen: &Screen, field: &str, text: &str) -> Screen {
        self.click(screen, field, 1);
        self.focus();
        let mut keys = vec!["End"];
        keys.extend(["BackSpace"; 9]);
        let press = [&["key", "--delay", "60"], &keys[..]].concat();
        let started = Instant::now();
        loop {
            self.handled(keys.len() as u32, || self.xdotool(&press));
            if self.look().typed_in(field).is_empty() {
                break;
            }
            assert!(started.elapsed() < PATIENCE, "the {field} field stays full");
        }
        self.type_text(text);
        self.after(screen)
    }

    /// What the window shows once all that it has handled is drawn, and it differs from `before`.
    pub fn after(&mut self, before: &Screen) -> Screen {
        let started = Instant::now();
        loop {
            let now = self.look();
            if now.frame != before.frame {
                return now;
            }
            let waited = started.elapsed();
            assert!(waited < PATIENCE, "nothing on show has changed");
            std::thread::sleep(AGAIN);
        }
    }

    /// Clicks a control and gives what the window then shows, which must differ from `before`.
    pub fn press(&mut self, before: &Screen, name: &str) -> Screen {
        self.click(before, name, 1);
        self.after(before)
    }

    /// The same where another scene comes up, such as the sheet or the question before the end. It
    /// gives the window time to take a press again.
    pub fn go(&mut self, before: &Screen, name: &str) -> Screen {
        let there = self.press(before, name);
        self.let_pass(NEW_SCENE);
        there
    }

    /// Asks the window to close as the button in a title bar does, and gives what it then shows.
    pub fn ask_to_close(&mut self, before: &Screen) -> Screen {
        self.send_the_wish_to_close();
        let there = self.after(before);
        self.let_pass(NEW_SCENE);
        there
    }

    fn send_the_wish_to_close(&self) {
        let (protocols, wish) = (self.atom("WM_PROTOCOLS"), self.atom("WM_DELETE_WINDOW"));
        let message = ClientMessageEvent::new(32, self.window, protocols, [wish, 0, 0, 0, 0]);
        let display = &self.display;
        let sent = display.send_event(false, self.window, EventMask::NO_EVENT, message);
        sent.expect("the display").check().expect("the message");
    }

    /// Ends the program from outside, as a crash or the machine would.
    pub fn kill(&mut self) {
        let program = self.program.get_mut();
        program.kill().expect("it can be ended");
        program.wait().expect("it has ended");
    }

    /// Closes the window by its title bar where nothing is asked any more.
    pub fn close(&mut self) {
        self.send_the_wish_to_close();
        self.ends_well();
    }

    /// Clicks a control that must do nothing, and fails unless the window then shows what it
    /// showed before.
    pub fn press_in_vain(&mut self, before: &Screen, name: &str) -> Screen {
        self.click(before, name, 1);
        let now = self.look();
        assert!(
            now.frame == before.frame,
            "{name:?} changed what is on show"
        );
        now
    }

    /// Clicks a control that closes the window, and fails unless the program then ends, by
    /// itself and well.
    pub fn press_to_close(&mut self, before: &Screen, name: &str) {
        self.click(before, name, 1);
        self.ends_well();
    }

    fn ends_well(&mut self) {
        let started = Instant::now();
        let ended = loop {
            if let Some(ended) = self
                .program
                .get_mut()
                .try_wait()
                .expect("the program's state")
            {
                break ended;
            }
            assert!(started.elapsed() < PATIENCE, "the program goes on");
            std::thread::sleep(EVERY);
        };
        assert!(ended.success(), "the program ended badly: {ended}");
        assert_eq!(self.own_window(), None, "its window is gone");
    }

    /// Sends real input through the X server.
    fn xdotool(&self, arguments: &[&str]) {
        let mut xdotool = Command::new("xdotool");
        let done = xdotool
            .env("DISPLAY", &self.server.name)
            .args(arguments)
            .status();
        let done = done.unwrap_or_else(|error| panic!("install xdotool: {error}"));
        assert!(done.success(), "xdotool {arguments:?} failed");
    }

    /// Keeps the picture of a consequential step where `POKER_WINDOW_CAPTURES` says.
    pub fn keep(&mut self, screen: &Screen, step: &str) {
        if let Some(folder) = std::env::var_os("POKER_WINDOW_CAPTURES") {
            self.kept += 1;
            let file = format!("{}-{:02}-{step}-{}.png", self.journey, self.kept, self.size);
            let kept = screen.frame.save(Path::new(&folder).join(file));
            kept.expect("the picture is kept");
        }
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let time = self.started.elapsed().as_secs_f32();
        let ended = if std::thread::panicking() {
            if let Some(ended) = self.has_ended() {
                eprintln!(
                    "the program ended, {ended}{}",
                    for_want_of_memory(&self.log())
                );
            }
            eprintln!("the program's log:\n{}", self.log());
            "failed after"
        } else {
            "took"
        };
        println!("{}: {}, {ended} {time:.1} s", self.journey, self.size);
        let program = self.program.get_mut();
        let _ = program.kill();
        let _ = program.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// How many keys are let go while `text` is typed. A capital takes Shift too. So would a sign such
/// as `?`, which no journey types.
fn keys_let_go(text: &str) -> u32 {
    let capitals = text.chars().filter(|it| it.is_uppercase()).count();
    (text.chars().count() + capitals) as u32
}

fn signal(name: &str, process: &str) {
    let sent = Command::new("kill").args(["-s", name, process]).status();
    let sent = sent.unwrap_or_else(|error| panic!("install kill: {error}"));
    assert!(sent.success(), "SIG{name} reaches the program");
}

/// The first line of one kind in a report, once there is a report.
fn said(report: &str, kind: &str) -> Option<Shown> {
    report.lines().map(reported).find(|it| it.kind == kind)
}

/// The time on the clock that the test moves, and that of the next event if one is to come.
fn clock(report: &str) -> Option<(Duration, Option<Duration>)> {
    let time = |words: String| words.parse().ok().map(Duration::from_millis);
    let now = said(report, "clock").map(|it| time(it.words).expect("a time"))?;
    Some((now, said(report, "next").and_then(|it| time(it.words))))
}

fn reported(line: &str) -> Shown {
    let fields: Vec<&str> = line.splitn(6, '\t').collect();
    let [kind, x, y, width, height, words] = fields[..] else {
        panic!("the report has a broken line: {line:?}");
    };
    let number = |text: &str| text.parse().expect("a number of pixels");
    Shown {
        kind: kind.to_owned(),
        area: Area {
            x: number(x),
            y: number(y),
            width: number(width),
            height: number(height),
        },
        words: words.to_owned(),
    }
}

/// What to add when the program quit because no memory was left to draw in, by its log. Other
/// windows can have filled the graphics card, so this says what the card holds now.
fn for_want_of_memory(log: &str) -> String {
    if !log.contains("Quitting the application due to OutOfMemory RenderError") {
        return String::new();
    }
    let mut card = Command::new("timeout");
    let card = card.args([
        "5",
        "nvidia-smi",
        "--query-gpu=memory.used,memory.total",
        "--format=csv,noheader",
    ]);
    let held = card.output().map(|it| it.stdout).unwrap_or_default();
    let held = String::from_utf8_lossy(&held);
    let held = Some(held.trim()).filter(|it| !it.is_empty());
    format!(
        ": no memory was left to draw in. The README says when to play this journey again. In use \
         on the graphics card now, and in all: {}",
        held.unwrap_or("unknown")
    )
}
