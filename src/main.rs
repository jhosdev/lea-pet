//! Lea, a desktop cat. Plain Win32, no crates, no network, no files written.
//! She only knows three things about your computer: where the cursor is, where
//! the active window is, and how long since you last touched anything. She never
//! sees what you type.
#![windows_subsystem = "windows"]

mod win;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ptr::{null, null_mut};
use win::*;

const CELL: i32 = 48; // sprite cell, in art pixels
const COLS: usize = 9;
const FEET: i32 = 47; // first art row under her feet
static ART: &[u8] = include_bytes!("../lea.bin");

// Rows in the sheet. Halloween rows sit 6 below the everyday ones.
const SIT: u8 = 0;
const WALK: u8 = 1;
const SITDOWN: u8 = 2;
const GROOM: u8 = 3;
const LIE: u8 = 4;
const STRETCH: u8 = 5;
const DONUT: u8 = 12;

const TICK: u32 = 125;
const STEP: i32 = 2; // art pixels per walk frame, so her paws don't slide

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pose {
    Sit,
    Stand,
    Lie,
}

/// One drawn frame: which cell, for how long, how far she moves, and the pose she ends in.
#[derive(Clone, Copy)]
struct Frame {
    row: u8,
    col: u8,
    ms: u32,
    dx: i32,
    pose: Pose,
}

#[derive(Clone, Copy)]
enum Place {
    Floor,
    /// Sitting on the top edge of a window; `x` is relative to its left side.
    Perch { on: Hwnd, x: i32 },
    Hop { from: (i32, i32), on: Hwnd, x: i32, t: f32, len: f32 },
    Fall { y: f32, vy: f32 },
    Held { grab: (i32, i32) },
}

struct Lea {
    hwnd: Hwnd,
    sheet: Vec<u8>,
    pal: Vec<u32>,
    canvas: Canvas,
    scale: i32,
    x: i32, // left of her cell, in screen pixels
    y: i32, // her feet
    right: bool,
    place: Place,
    now: Frame,
    left_ms: u32,
    queue: VecDeque<Frame>,
    last: u64,
    hover: bool,
    press: Option<(i32, i32)>,
    front: Hwnd,
    front_since: u64,
    napping: bool,
    hidden: bool,
    drawn: (u8, u8, bool, i32, i32, i32),
    rng: u64,
}

thread_local!(static LEA: RefCell<Option<Lea>> = const { RefCell::new(None) });

impl Lea {
    fn rand(&mut self, n: u64) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng % n.max(1)
    }

    fn size(&self) -> i32 {
        CELL * self.scale
    }

    // ---- choreography -------------------------------------------------

    fn end_pose(&self) -> Pose {
        self.queue.back().unwrap_or(&self.now).pose
    }

    fn put(&mut self, row: u8, cols: &[u8], ms: u32, pose: Pose) {
        self.queue.extend(cols.iter().map(|&col| Frame { row, col, ms, dx: 0, pose }));
    }

    /// Queue whatever it takes to get from the current pose to `to`.
    fn go(&mut self, to: Pose) {
        loop {
            match (self.end_pose(), to) {
                (a, b) if a == b => return,
                (Pose::Sit, Pose::Lie) => self.put(LIE, &[4], TICK * 3, Pose::Lie),
                (Pose::Sit, _) => self.put(SITDOWN, &[3, 2, 1, 0], TICK, Pose::Stand),
                (Pose::Stand, _) => self.put(SITDOWN, &[1, 2, 3], TICK, Pose::Sit),
                (Pose::Lie, _) => self.stretch(),
            }
        }
    }

    fn stretch(&mut self) {
        self.put(STRETCH, &[0, 1, 2, 1, 0], TICK * 4, Pose::Stand);
    }

    fn sit(&mut self) {
        self.go(Pose::Sit);
        let loops = 1 + self.rand(2);
        for _ in 0..loops {
            self.put(SIT, &[0, 1, 2, 1, 0, 3], TICK * 3, Pose::Sit);
            self.put(SIT, &[0, 4], TICK, Pose::Sit);
            self.put(SIT, &[0, 1, 2, 1, 0], TICK * 3, Pose::Sit);
            self.put(SIT, &[5, 0], TICK, Pose::Sit);
        }
        if self.rand(3) == 0 {
            self.put(SIT, &[4], TICK, Pose::Sit);
            self.put(SIT, &[6], TICK * 14, Pose::Sit);
            self.put(SIT, &[4, 0], TICK, Pose::Sit);
        }
    }

    fn groom(&mut self) {
        self.go(Pose::Sit);
        self.put(GROOM, &[0, 1, 2, 1, 2, 1, 2, 3], TICK * 2, Pose::Sit);
    }

    fn loaf(&mut self) {
        self.go(Pose::Lie);
        self.put(LIE, &[4], TICK * 16, Pose::Lie);
        self.put(LIE, &[8, 5], TICK, Pose::Lie);
        let side = 6 + self.rand(2) as u8;
        self.put(LIE, &[side], TICK * 12, Pose::Lie);
        self.put(LIE, &[5, 8], TICK, Pose::Lie);
        self.put(LIE, &[4], TICK * 10, Pose::Lie);
    }

    fn sleep(&mut self, donut: bool) {
        self.go(Pose::Lie);
        self.put(LIE, &[8, 8, 5, 5], TICK, Pose::Lie);
        let breaths = 12 + self.rand(24);
        for _ in 0..breaths {
            self.put(if donut { DONUT } else { LIE }, &[0, 1, 2, 3], TICK * 4, Pose::Lie);
        }
    }

    fn walk_to(&mut self, to: i32) {
        let stride = STEP * self.scale;
        let (lo, hi) = self.range();
        let d = to.clamp(lo, hi) - self.x;
        let n = d.abs() / stride;
        if n < 6 {
            return self.sit();
        }
        self.go(Pose::Stand);
        self.right = d > 0;
        for i in 0..n {
            // Ease into and out of the walk.
            let ms = match i.min(n - 1 - i) {
                0 => 170,
                1 => 135,
                2 => 115,
                _ => 100,
            };
            let f = Frame { row: WALK, col: (i % 8) as u8, ms, dx: stride * d.signum(), pose: Pose::Stand };
            self.queue.push_back(f);
        }
        self.sit();
    }

    fn slow_blink(&mut self) {
        // How a cat says it back.
        self.queue.clear();
        if self.now.pose == Pose::Lie {
            self.put(LIE, &[8, 4], TICK * 2, Pose::Lie);
            self.put(LIE, &[8], TICK * 2, Pose::Lie);
            self.put(LIE, &[5], TICK * 8, Pose::Lie);
            self.put(LIE, &[8], TICK * 2, Pose::Lie);
            self.put(LIE, &[4], TICK * 10, Pose::Lie);
        } else {
            self.go(Pose::Sit);
            self.put(SIT, &[0], TICK * 3, Pose::Sit);
            self.put(SIT, &[4], TICK * 8, Pose::Sit);
            self.put(SIT, &[0], TICK * 10, Pose::Sit);
        }
        self.left_ms = 0;
    }

    /// Nothing queued: what would a cat do now?
    fn decide(&mut self) {
        let idle = idle_ms();
        if self.hover && self.now.pose != Pose::Lie {
            self.go(Pose::Sit);
            return self.put(SIT, &[0], TICK * 4, Pose::Sit);
        }
        if idle > 60_000 {
            let donut = if self.now.pose == Pose::Lie && self.now.row >= LIE { self.now.row == DONUT } else { self.rand(6) == 0 };
            return self.sleep(donut);
        }
        match self.rand(100) {
            0..=19 if self.try_hop() => {}
            0..=34 => {
                let (lo, hi) = self.range();
                let to = lo + self.rand((hi - lo).max(1) as u64) as i32;
                self.walk_to(to);
            }
            35..=46 => {
                // Come and see what you're doing.
                let c = cursor();
                self.walk_to(c.0 - self.size() / 2);
            }
            47..=62 => self.groom(),
            63..=80 => self.loaf(),
            81..=89 => {
                let donut = self.rand(6) == 0;
                self.sleep(donut)
            }
            _ => self.sit(),
        }
    }

    // ---- the world ----------------------------------------------------

    /// How far left and right she can go where she is.
    fn range(&self) -> (i32, i32) {
        let w = self.size();
        match self.place {
            Place::Perch { on, .. } => {
                let (r, a) = (frame(on), work_area(self.x + w / 2, self.y - 1));
                let lo = r.left.max(a.left);
                (lo, (r.right.min(a.right) - w).max(lo))
            }
            _ => {
                let a = work_area(self.x + w / 2, self.y - 1);
                (a.left, (a.right - w).max(a.left))
            }
        }
    }

    /// Can she stand on this window? It needs headroom and some width.
    fn perchable(&self, h: Hwnd) -> bool {
        if h.is_null() || h == self.hwnd || !solid(h) {
            return false;
        }
        let (r, w) = (frame(h), self.size());
        let a = work_area((r.left + r.right) / 2, r.top.max(0) + 1);
        r.right.min(a.right) - r.left.max(a.left) > w * 2 && r.top - a.top >= FEET * self.scale && r.top < a.bottom - w / 2
    }

    fn try_hop(&mut self) -> bool {
        let on = self.front;
        if !matches!(self.place, Place::Floor) || !self.perchable(on) {
            return false;
        }
        let (r, w) = (frame(on), self.size());
        let a = work_area((r.left + r.right) / 2, r.top.max(0) + 1);
        let (lo, hi) = (r.left.max(a.left), r.right.min(a.right) - w);
        let to = (self.x + w).clamp(lo, hi);
        let far = (((to - self.x).pow(2) + (r.top - self.y).pow(2)) as f32).sqrt();
        self.right = to >= self.x;
        self.queue.clear();
        self.place = Place::Hop { from: (self.x, self.y), on, x: to - r.left, t: 0.0, len: (far * 0.9).clamp(350.0, 900.0) };
        self.now = Frame { row: WALK, col: 2, ms: TICK, dx: 0, pose: Pose::Stand };
        true
    }

    fn fall(&mut self) {
        self.queue.clear();
        self.place = Place::Fall { y: self.y as f32, vy: 0.0 };
        self.now = Frame { row: WALK, col: 2, ms: TICK, dx: 0, pose: Pose::Stand };
    }

    fn land(&mut self) {
        self.queue.clear();
        self.left_ms = 0;
        self.sit();
    }

    fn watch_windows(&mut self, t: u64) {
        let f = unsafe { GetForegroundWindow() };
        if f != self.front && f != self.hwnd && !f.is_null() {
            self.front = f;
            self.front_since = t;
        }
        // Games and full-screen video get the screen to themselves.
        let away = self.napping || covers_screen(self.front);
        if away != self.hidden {
            self.hidden = away;
            unsafe { ShowWindow(self.hwnd, if away { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
            self.drawn.0 = 255;
        }
    }

    fn tick(&mut self) {
        let t = unsafe { GetTickCount64() };
        let dt = (t - self.last).min(250) as u32;
        self.last = t;
        self.watch_windows(t);
        if self.hidden {
            return self.pace(500);
        }
        match self.place {
            Place::Held { .. } => {}
            Place::Hop { from, on, x, t, len } => {
                if !self.perchable(on) {
                    self.fall();
                } else {
                    let (r, t) = (frame(on), (t + dt as f32 / len).min(1.0));
                    let (to, lift) = ((r.left + x, r.top), 40.0 * self.scale as f32);
                    self.x = from.0 + ((to.0 - from.0) as f32 * t) as i32;
                    self.y = from.1 + ((to.1 - from.1) as f32 * (1.0 - (1.0 - t).powi(2)) - lift * 4.0 * t * (1.0 - t) * 0.5) as i32;
                    self.place = Place::Hop { from, on, x, t, len };
                    if t >= 1.0 {
                        self.place = Place::Perch { on, x };
                        self.land();
                    }
                }
            }
            Place::Fall { y, vy } => {
                let vy = vy + 2600.0 * dt as f32 / 1000.0;
                let y = y + vy * dt as f32 / 1000.0;
                let a = work_area(self.x + self.size() / 2, self.y - 1);
                self.x = self.x.clamp(a.left, (a.right - self.size()).max(a.left));
                if y as i32 >= a.bottom {
                    self.y = a.bottom;
                    self.place = Place::Floor;
                    self.land();
                } else {
                    self.y = y as i32;
                    self.place = Place::Fall { y, vy };
                }
            }
            Place::Perch { on, x } => {
                let moved_on = self.front != on && t - self.front_since > 1500;
                let r = frame(on);
                if !self.perchable(on) || moved_on {
                    self.fall();
                } else {
                    let x = x.clamp(0, (r.right - r.left - self.size()).max(0));
                    self.place = Place::Perch { on, x };
                    self.x = r.left + x;
                    self.y = r.top;
                    self.animate(dt);
                }
            }
            Place::Floor => {
                let a = work_area(self.x + self.size() / 2, self.y - 1);
                self.y = a.bottom;
                self.x = self.x.clamp(a.left, (a.right - self.size()).max(a.left));
                self.animate(dt);
            }
        }
        self.draw();
        // Smooth when something moves, slow the rest of the time.
        let next = match self.place {
            Place::Floor => self.left_ms.clamp(15, 100),
            Place::Perch { .. } => 30,
            _ => 15,
        };
        self.pace(next);
    }

    fn pace(&self, ms: u32) {
        unsafe { SetTimer(self.hwnd, 1, ms, null()) };
    }

    fn animate(&mut self, dt: u32) {
        if self.hover && self.now.row == WALK && !self.queue.is_empty() {
            self.queue.clear();
        }
        if self.left_ms > dt {
            self.left_ms -= dt;
            return;
        }
        if self.queue.is_empty() {
            self.decide();
        }
        // try_hop leaves the queue empty: the next tick carries her through the air.
        if let Some(f) = self.queue.pop_front() {
            self.now = f;
            self.left_ms = f.ms;
            let (lo, hi) = self.range();
            let to = (self.x + f.dx).clamp(lo, hi);
            if let Place::Perch { on, x } = self.place {
                self.place = Place::Perch { on, x: x + to - self.x };
            }
            self.x = to;
        }
    }

    // ---- drawing ------------------------------------------------------

    fn draw(&mut self) {
        let cape = matches!(today(), (10, 15..=31) | (11, 1));
        let row = if cape && self.now.row < 6 { self.now.row + 6 } else { self.now.row };
        // Facing left is a mirror image, so frames with a "z" have their own copies.
        let (row, col) = match (row, self.now.col) {
            (DONUT, c) if !self.right => (DONUT, c + 4),
            (4, c @ 0..=3) if !self.right => (13, c),
            (10, c @ 0..=3) if !self.right => (13, c + 4),
            other => other,
        };
        let key = (row, col, self.right, self.x, self.y, self.scale);
        if key == self.drawn {
            return;
        }
        let redraw = (key.0, key.1, key.2, key.5) != (self.drawn.0, self.drawn.1, self.drawn.2, self.drawn.5);
        self.drawn = key;
        let (s, n) = (self.scale as usize, self.size() as usize);
        if redraw {
            self.canvas.fit(n as i32);
            let px = self.canvas.pixels();
            for y in 0..n {
                for x in 0..n {
                    let ax = if self.right { x / s } else { 47 - x / s };
                    let at = (row as usize * 48 + y / s) * COLS * 48 + col as usize * 48 + ax;
                    px[y * n + x] = self.pal[self.sheet[at] as usize];
                }
            }
        }
        self.canvas.show(self.hwnd, self.x, self.y - FEET * self.scale, n as i32);
    }
}

/// Run-length art: palette size, RGB triples, then (count, colour) pairs. Colour 0 is clear.
fn unpack() -> (Vec<u32>, Vec<u8>) {
    let n = ART[0] as usize;
    let mut pal: Vec<u32> = ART[1..1 + n * 3].chunks(3).map(|c| u32::from_be_bytes([255, c[0], c[1], c[2]])).collect();
    pal[0] = 0;
    let mut px = Vec::with_capacity(COLS * 48 * 14 * 48);
    for run in ART[1 + n * 3..].chunks(2) {
        px.extend(std::iter::repeat_n(run[1], run[0] as usize));
    }
    (pal, px)
}

fn with<R>(f: impl FnOnce(&mut Lea) -> R) -> Option<R> {
    LEA.with(|c| c.try_borrow_mut().ok()?.as_mut().map(f))
}

fn menu(h: Hwnd) {
    let Some((scale, napping)) = with(|l| (l.scale, l.napping)) else { return };
    let pick = popup(
        h,
        &[
            (1, if napping { "Wake her up" } else { "Go nap (hide her)" }, false),
            (2, "Put the donut on", false),
            (0, "", false),
            (12, "Small", scale == 2),
            (13, "Medium", scale == 3),
            (14, "Big", scale == 4),
            (0, "", false),
            (9, "Quit", false),
        ],
    );
    with(|l| match pick {
        1 => l.napping = !l.napping,
        2 => {
            l.napping = false;
            l.queue.clear();
            l.left_ms = 0;
            l.sleep(true);
        }
        12..=14 => l.scale = pick - 10,
        _ => {}
    });
    if pick == 9 {
        unsafe { DestroyWindow(h) };
    }
}

unsafe extern "system" fn proc(h: Hwnd, msg: u32, w: usize, p: isize) -> isize {
    match msg {
        WM_TIMER => {
            with(Lea::tick);
        }
        WM_LBUTTONDOWN => {
            SetCapture(h);
            with(|l| l.press = Some(cursor()));
        }
        WM_MOUSEMOVE => {
            let c = cursor();
            with(|l| {
                if !l.hover {
                    l.hover = true;
                    track_leave(h);
                }
                if let Place::Held { grab } = l.place {
                    (l.x, l.y) = (c.0 - grab.0, c.1 - grab.1);
                    l.draw();
                } else if let Some(p) = l.press {
                    if (c.0 - p.0).abs().max((c.1 - p.1).abs()) > 4 {
                        l.queue.clear();
                        l.place = Place::Held { grab: (p.0 - l.x, p.1 - l.y) };
                        l.now = Frame { row: WALK, col: 2, ms: TICK, dx: 0, pose: Pose::Stand };
                    }
                }
            });
        }
        WM_MOUSELEAVE => {
            with(|l| l.hover = false);
        }
        WM_LBUTTONUP => {
            with(|l| {
                let clicked = l.press.take().is_some();
                match l.place {
                    Place::Held { .. } => l.fall(),
                    Place::Floor | Place::Perch { .. } if clicked => l.slow_blink(),
                    _ => {}
                }
            });
            ReleaseCapture();
        }
        // Capture can be taken away mid-drag (Alt+Tab, a UAC prompt): put her down.
        WM_CAPTURECHANGED => {
            with(|l| {
                l.press = None;
                if let Place::Held { .. } = l.place {
                    l.fall();
                }
            });
        }
        WM_RBUTTONUP => menu(h),
        WM_TRAY if matches!(p as u32 & 0xffff, WM_RBUTTONUP | WM_LBUTTONUP) => menu(h),
        WM_DESTROY => {
            tray(h, null_mut(), false);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, msg, w, p),
    }
    0
}

fn main() {
    let Some(h) = open("LeaDesktopPet", "Lea", proc) else { return };
    let (pal, sheet) = unpack();
    let t = unsafe { GetTickCount64() };
    let c = cursor();
    let a = work_area(c.0, c.1);
    let scale = if dpi() >= 144 { 3 } else { 2 };

    // Tray icon: her face, cut from the sitting frame.
    let mut face = vec![0u32; 32 * 32];
    for y in 0..22 {
        for x in 0..22 {
            face[(y + 5) * 32 + x + 5] = pal[sheet[(y + 8) * COLS * 48 + x + 16] as usize];
        }
    }
    let icon = icon(&face, 32);
    tray(h, icon, true);

    let sit = Frame { row: SIT, col: 0, ms: 400, dx: 0, pose: Pose::Sit };
    let lea = Lea {
        hwnd: h,
        sheet,
        pal,
        canvas: Canvas::default(),
        scale,
        x: a.right - CELL * scale - 24 * scale,
        y: a.bottom,
        right: false,
        place: Place::Floor,
        now: sit,
        left_ms: 1200,
        queue: VecDeque::new(),
        last: t,
        hover: false,
        press: None,
        front: null_mut(),
        front_since: t,
        napping: false,
        hidden: false,
        drawn: (255, 0, false, 0, 0, 0),
        rng: t | 1,
    };
    LEA.with(|c| *c.borrow_mut() = Some(lea));
    with(Lea::tick);
    unsafe { ShowWindow(h, SW_SHOWNOACTIVATE) };
    run();
}
