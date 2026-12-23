//! What a test does at the real window: open the real program on an X11 display of its own, find
//! its window, read what it shows and use the mouse and the keyboard. It knows nothing of poker.
//!
//! What is on show comes from two places that check each other: the program's own report of its
//! words and controls with their rectangles, and the pixels that the X server holds.

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use image::RgbImage;
use unfolded_dev_tools::window_capture;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, MapState, Window};
use x11rb::rust_connection::RustConnection;

/// How long the window may take to open, or to show what was asked of it.
const PATIENCE: Duration = Duration::from_secs(90);

/// How long the window must stay the same to count as settled, for each of its pixels that stands
/// for one of the still's. The X server of the test copies every frame: at the owner's size even
/// an empty window takes it 0.3 seconds, and about a second while the test reads the pixels too.
const STILL: Duration = Duration::from_millis(500);

const EVERY: Duration = Duration::from_millis(40);

/// How long deletions sent to a field may take to show before they are sent again.
const AGAIN: Duration = Duration::from_secs(3);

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
        // Help's column scrolls too. Only a line its edge cuts is spared, as what is cut is
        // reported by its visible part, so every whole line in Help is still checked.
        let column = self.control("your hand in help");
        let cut = |line: &Shown| {
            column.is_some_and(|it| {
                let (top, foot) = (line.area.y, line.area.y + line.area.height);
                line.area.starts_in(&it) && (top <= it.y + 1.0 || foot >= it.y + it.height - 1.0)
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
/// `scripts/check-window` already holds the lock when it starts this test, and says so.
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
        let screen = format!("{}x{}x24", size.width, size.height);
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

/// The program at work, with its window open.
pub struct Desk {
    /// The connection closes before its server does.
    display: RustConnection,
    server: Server,
    program: Child,
    window: Window,
    size: Size,
    folder: PathBuf,
    journey: &'static str,
    kept: u32,
}

impl Desk {
    /// Opens the program that the owner plays.
    pub fn open(journey: &'static str, size: Size) -> Self {
        let program = Command::new(env!("CARGO_BIN_EXE_poker-window"));
        Desk::with(program, journey, size)
    }

    /// Opens the same window on another staged hand of `other_staged_hands.rs`.
    pub fn open_on(hand: &str, journey: &'static str, size: Size) -> Self {
        let mut program = Command::new(env!("CARGO_BIN_EXE_other-staged-hands"));
        program.arg(hand);
        Desk::with(program, journey, size)
    }

    /// Starts `program` from a folder outside the checkout, on a display of its own, and makes
    /// sure of its window: that it is this program's, with the right title, size and scale, and
    /// has the keyboard.
    fn with(mut program: Command, journey: &'static str, size: Size) -> Self {
        one_run_at_a_time();
        let server = Server::start(size);
        let connected = x11rb::connect(Some(&server.name));
        let (display, _) = connected.expect("the X11 display answers");
        let folder = format!(
            "poker-window-{}-{journey}-{size}{}",
            std::process::id(),
            server.name
        );
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&folder).expect("a folder for the report");
        let log = std::fs::File::create(folder.join("log")).expect("a file for the log");
        let program = program
            .current_dir(&folder)
            .args(["--report", "report"])
            .env("DISPLAY", &server.name)
            .env_remove("WAYLAND_DISPLAY")
            .env("WINIT_X11_SCALE_FACTOR", size.scale.to_string())
            .stdin(Stdio::null())
            .stdout(log.try_clone().expect("the log"))
            .stderr(log)
            .spawn()
            .expect("the program starts");
        let mut desk = Desk {
            display,
            server,
            program,
            window: 0,
            size,
            folder,
            journey,
            kept: 0,
        };
        let started = Instant::now();
        desk.window = loop {
            if let Some(window) = desk.own_window() {
                break window;
            }
            let ended = desk.program.try_wait().expect("the program's state");
            assert!(ended.is_none(), "the program ended: {}", desk.log());
            assert!(started.elapsed() < PATIENCE, "no window: {}", desk.log());
            std::thread::sleep(EVERY);
        };
        assert_eq!(desk.title(), "The Side Pot", "the window's title");
        // The program asks for the full screen. No window manager runs on the display to grant
        // it, so the test gives the window that size instead.
        let (id, width) = (desk.window.to_string(), size.width.to_string());
        desk.xdotool(&["windowmove", &id, "0", "0"]);
        desk.xdotool(&["windowsize", &id, &width, &size.height.to_string()]);
        while desk.geometry() != (size.width, size.height) {
            assert!(started.elapsed() < PATIENCE, "it keeps its first size");
            std::thread::sleep(EVERY);
        }
        desk.focus();
        desk.look();
        println!("{journey}: {size}, drawn by {}", desk.adapter());
        desk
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
                if mapped && pid == Ok(self.program.id()) {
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

    /// What the window shows once it has drawn something and stopped changing. The program hands
    /// a picture to the X server, which can be late too, so while a reported word has no pixels
    /// yet, this looks again (#52).
    pub fn look(&mut self) -> Screen {
        let started = Instant::now();
        loop {
            let screen = self.settled();
            let Some(undrawn) = screen.check_words() else {
                return screen;
            };
            assert!(started.elapsed() < PATIENCE, "{undrawn:?} is not drawn");
        }
    }

    /// The report and its picture, once that is drawn and both have stayed the same. A picture
    /// from before the report can stay the same too, for as long as the window is held up (#52).
    fn settled(&self) -> Screen {
        let both = |desk: &Desk| {
            let report = desk.read("report");
            let drawn = !report.is_empty() && desk.read("report.drawn") == report;
            (drawn.then_some(report), desk.frame())
        };
        let started = Instant::now();
        let mut last = both(self);
        let mut since = Instant::now();
        // It ends on a second reading, however long the test itself was held up after the first.
        let (report, frame) = loop {
            assert!(
                started.elapsed() < PATIENCE,
                "it never settles: {}",
                self.log()
            );
            std::thread::sleep(EVERY);
            let now = both(self);
            let blank = now.1.pixels().all(|it| it == now.1.get_pixel(0, 0));
            if now != last || blank {
                (last, since) = (now, Instant::now());
            } else if since.elapsed() >= STILL * self.size.scale.pow(2)
                && let (Some(report), frame) = now
            {
                break (report, frame);
            }
        };
        let (mut controls, mut lines) = (Vec::new(), Vec::new());
        let mut window = None;
        for shown in report.lines().map(reported) {
            match shown.kind.as_str() {
                "window" => window = Some(shown),
                "control" => controls.push(shown),
                "inputs" => {}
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

    /// Clicks a control, as often as `times`, as a hand does: arriving beside it, resting on it,
    /// pressing and letting go. A click that is over within one frame would be lost.
    pub fn click(&mut self, screen: &Screen, name: &str, times: u32) {
        self.approach(screen, name);
        self.handled(2 * times, || {
            for _ in 0..times {
                self.xdotool(&["mousedown", "1"]);
                std::thread::sleep(Duration::from_millis(90));
                self.xdotool(&["mouseup", "1"]);
                std::thread::sleep(Duration::from_millis(90));
            }
        });
    }

    /// Sends the window so many `inputs` by `send`, and waits until it has handled them all, by
    /// its report. The pixels cannot tell: at the end of a panel a turn of the wheel rightly
    /// changes nothing on show, a press lights its control up before its release does anything,
    /// and a number shows digit by digit (#52).
    fn handled(&self, inputs: u32, send: impl FnOnce()) {
        let all = self.inputs() + inputs;
        send();
        let started = Instant::now();
        while self.inputs() < all {
            assert!(
                started.elapsed() < PATIENCE,
                "the window handled {} inputs, and not the {all} it was sent",
                self.inputs()
            );
            std::thread::sleep(EVERY);
        }
    }

    /// How many inputs the window has handled since it opened, by its report.
    fn inputs(&self) -> u32 {
        let report = self.read("report");
        let mut lines = report.lines().map(reported);
        let inputs = lines.find(|it| it.kind == "inputs");
        let inputs = inputs.expect("the report counts the input").words;
        inputs.parse().expect("a number of inputs")
    }

    /// Moves the pointer onto the middle of a named part of the window from just beside it, as a
    /// hand arrives.
    fn approach(&self, screen: &Screen, name: &str) {
        let (x, y) = screen.area_of(name).middle();
        self.point(x - 6.0, y - 3.0);
        self.point(x, y);
    }

    fn point(&self, x: f32, y: f32) {
        let (x, y) = ((x as i32).to_string(), (y as i32).to_string());
        self.xdotool(&["mousemove", "--window", &self.window.to_string(), &x, &y]);
        std::thread::sleep(Duration::from_millis(150));
    }

    /// Turns the mouse's wheel `times` down, or up, over a named part of the window, and looks
    /// once it settles, whether or not anything moved.
    pub fn wheel(&mut self, screen: &Screen, name: &str, down: bool, times: u32) -> Screen {
        self.approach(screen, name);
        self.turn(down, times);
        self.look()
    }

    /// Turns the wheel where the pointer is, `times` notches down or up. One xdotool sends them
    /// all, as a quick hand does: the window takes every notch, however many come in one of its
    /// frames. A notch to a process of its own cost Help's walks most of their time.
    fn turn(&self, down: bool, times: u32) {
        let button = if down { "5" } else { "4" };
        let repeat = times.to_string();
        // The X server of the test sends a notch as the press and the release of a button, and
        // winit passes on both.
        self.handled(2 * times, || {
            self.xdotool(&["click", "--repeat", &repeat, "--delay", "10", button]);
        });
    }

    /// Gives the window no processor time from now until `time` has passed, as a busy machine
    /// can. What is sent to it meanwhile waits for it.
    pub fn hold_up(&self, time: Duration) {
        let program = self.program.id().to_string();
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
        std::thread::sleep(Duration::from_millis(90));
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

    /// Presses keys, by xdotool's names for them, one after another. It does not wait until the
    /// window has handled them: while a letter is composed in a field, fewer arrive than are sent.
    pub fn keys(&mut self, keys: &[&str]) {
        self.focus();
        for key in keys {
            self.xdotool(&["key", "--delay", "60", key]);
        }
    }

    /// Holds a key down, by xdotool's name for it, until [`Self::release`].
    pub fn hold(&mut self, key: &str) {
        self.focus();
        self.xdotool(&["keydown", key]);
    }

    pub fn release(&mut self, key: &str) {
        self.xdotool(&["keyup", key]);
    }

    /// Takes the keyboard from the window, as another window would.
    pub fn focus_away(&mut self) {
        let root = self.display.setup().roots[0].root;
        self.xdotool(&["windowfocus", "--sync", &root.to_string()]);
        let focus = self.display.get_input_focus().expect("the display");
        let focus = focus.reply().expect("the focus").focus;
        assert_ne!(focus, self.window, "the window has lost the keyboard");
    }

    /// Types `text` where the keyboard is, with no click first.
    pub fn type_text(&mut self, text: &str) {
        // A capital takes Shift too. So would a sign such as `?`, which no journey types.
        let capitals = text.chars().filter(|it| it.is_uppercase()).count();
        let keys = (text.chars().count() + capitals) as u32;
        self.handled(2 * keys, || {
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
            self.handled(2 * keys.len() as u32, || self.xdotool(&press));
            let sent = Instant::now();
            // One look for each wait: a look waits until the window has stayed the same.
            let emptied = loop {
                let empty = self.look().typed_in(field).is_empty();
                if empty || sent.elapsed() >= AGAIN {
                    break empty;
                }
                std::thread::sleep(EVERY);
            };
            if emptied {
                break;
            }
            assert!(started.elapsed() < PATIENCE, "the {field} field stays full");
        }
        self.type_text(text);
        self.after(screen)
    }

    /// What the window shows once it has changed from `before` and stopped changing.
    pub fn after(&mut self, before: &Screen) -> Screen {
        let started = Instant::now();
        while self.frame() == before.frame {
            let waited = started.elapsed();
            assert!(waited < PATIENCE, "nothing on show has changed");
            std::thread::sleep(EVERY);
        }
        self.look()
    }

    /// Clicks a control and gives what the window then shows, which must differ from `before`.
    pub fn press(&mut self, before: &Screen, name: &str) -> Screen {
        self.click(before, name, 1);
        self.after(before)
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
        let started = Instant::now();
        let ended = loop {
            if let Some(ended) = self.program.try_wait().expect("the program's state") {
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
        if std::thread::panicking() {
            eprintln!("the program's log:\n{}", self.log());
        }
        let _ = self.program.kill();
        let _ = self.program.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn signal(name: &str, process: &str) {
    let sent = Command::new("kill").args(["-s", name, process]).status();
    let sent = sent.unwrap_or_else(|error| panic!("install kill: {error}"));
    assert!(sent.success(), "SIG{name} reaches the program");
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
