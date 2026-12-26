//! The sheet itself: a window nobody can click, lying just above the file
//! manager. It wakes for real events and otherwise does nothing at all.

use crate::{
    brain::Brain,
    draw::{rect, Look, Rect},
    eyes::{host, Eyes, Host, Unread, View},
    paint::{Sheet, Words},
    peek::Album,
    scene::{Deed, Scene, SLOW},
    visits::Visits,
    words,
};
use std::{
    cell::RefCell,
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::{
        atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed},
        mpsc::{channel, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{w, BOOL, HSTRING, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{
            Com::{CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED},
            LibraryLoader::GetModuleHandleW,
            Recovery::{RegisterApplicationRestart, RESTART_NO_REBOOT},
            Registry::*,
            Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL},
        },
        UI::{
            Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK},
            HiDpi::*,
            Input::KeyboardAndMouse::{GetLastInputInfo, ReleaseCapture, SetCapture, LASTINPUTINFO},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};

/// Nobody sees this name. It stays the one from when the program was called RE
/// Range, so copies from before and after find each other and only one ever draws.
pub const CLASS: PCWSTR = w!("RERangeGlass");
const SEEN: u32 = WM_APP + 1;
const NEWS: u32 = WM_APP + 2;
const TRAY: u32 = WM_APP + 3;
/// After a click, a key or the wheel, keep looking for this long.
const LIVELY: Duration = Duration::from_millis(420);
/// How long the graphics card stays reserved after the last number is gone.
const LINGER: Duration = Duration::from_secs(20);

pub struct Setup {
    pub fonts: &'static [&'static [u8]],
    pub look: fn(dark: bool) -> Look,
    pub english: fn() -> bool,
    pub starts_with_windows: fn() -> bool,
    pub start_with_windows: fn(bool),
    /// Where to note down when each folder was last opened.
    pub visits: fn() -> Option<PathBuf>,
    /// Turned off from the tray, so it should stay off next time.
    pub turned_off: fn(),
}

/// While testing, one named window is followed and nobody's focus is taken.
fn named() -> Option<HWND> {
    static NAMED: std::sync::OnceLock<Option<isize>> = std::sync::OnceLock::new();
    NAMED
        .get_or_init(|| std::env::var("RE_ARRANGE_WATCH").ok()?.parse().ok())
        .map(|window| HWND(window as _))
}

/// A test runs beside the reader's own copy and is not mistaken for it.
fn class() -> PCWSTR {
    if named().is_some() {
        w!("REArrangeTest")
    } else {
        CLASS
    }
}

/// The part of the program that lies over the file manager, if it is running.
pub fn running() -> Option<HWND> {
    unsafe { FindWindowExW(None, None, class(), None).ok() }
}

/// The title nobody sees, which tells one copy from another: the version, and
/// where its file is and when that was written.
fn title() -> String {
    let mut copy = std::hash::DefaultHasher::new();
    if let Ok(exe) = std::env::current_exe() {
        (exe.metadata().and_then(|m| m.modified()).ok(), exe).hash(&mut copy);
    }
    format!("RE Arrange {} {:x}", env!("CARGO_PKG_VERSION"), copy.finish())
}

/// True when it is running and is as new as this program.
pub fn current() -> bool {
    let mut found = [0u16; 64];
    running().is_some_and(|window| {
        let len = unsafe { GetWindowTextW(window, &mut found) } as usize;
        String::from_utf16_lossy(&found[..len]) == title()
    })
}

/// Asks it to stop and waits until it has.
pub fn stop() {
    if let Some(window) = running() {
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        for _ in 0..100 {
            if running().is_none() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

struct Seen {
    view: Result<Option<View>, Unread>,
    at: Instant,
    took: Duration,
}

struct Glass {
    window: HWND,
    setup: Setup,
    scene: Scene,
    words: Words,
    sheet: Option<Sheet>,
    /// The file manager being looked at.
    target: Option<(HWND, Host)>,
    ears: Vec<HWINEVENTHOOK>,
    /// The window in front as it was last dealt with, and whether it was minimised.
    judged: (HWND, bool),
    ask: Sender<(isize, Host)>,
    seen: Arc<Mutex<Option<Seen>>>,
    asking: bool,
    asked: Instant,
    last_seen: Instant,
    lively: Instant,
    settled: Instant,
    shifting: bool,
    input: u32,
    pointer: POINT,
    room: Rect,
    /// Lies on the panel and takes the mouse there. The window everything is drawn on
    /// lets it through everywhere: one with its kind of contents cannot be switched
    /// between the two, Windows goes on giving the mouse to what is below.
    touch: HWND,
    /// Where that is now, when the panel is open.
    reach: Option<Rect>,
    pressed: Option<(Instant, POINT)>,
    /// The left button was down when last asked.
    down: bool,
    /// Since when the file manager has not answered.
    lost: Option<Instant>,
    /// When it was last put above the file manager.
    placed: Instant,
    drawn: Instant,
    used: Instant,
    ops: Vec<crate::draw::Op>,
    frames: Vec<f32>,
    /// The most a frame took to think and to draw, and all the drawing together.
    worst: [f32; 3],
    tally: (Instant, [u32; 3]),
    log: bool,
}

thread_local!(static GLASS: RefCell<Option<Glass>> = const { RefCell::new(None) });
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The message with which a new taskbar makes itself known.
static TASKBAR: AtomicU32 = AtomicU32::new(0);

fn post(message: u32) {
    let window = HWND(WINDOW.load(Relaxed) as _);
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) };
}

/// Runs until it is told to stop. Returns at once when a copy is already running.
pub fn run(setup: Setup) -> windows::core::Result<()> {
    if running().is_some() {
        return Ok(());
    }
    let name = class();
    unsafe {
        // Should it ever fall over, Windows starts it again. After a restart of the
        // computer it comes back with the other programs instead.
        let _ = RegisterApplicationRestart(w!("--numbers"), RESTART_NO_REBOOT);
        TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        words::set_english((setup.english)());
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            lpszClassName: name,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            style: CS_DBLCLKS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let window = CreateWindowExW(
            style,
            name,
            &HSTRING::from(title()),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        WINDOW.store(window.0 as isize, Relaxed);
        let class = WNDCLASSW {
            lpfnWndProc: Some(touched),
            hInstance: instance.into(),
            lpszClassName: w!("REArrangePanel"),
            style: CS_DBLCLKS,
            ..Default::default()
        };
        RegisterClassW(&class);
        // Without a surface of its own nothing of it can be seen. Its owner is the window
        // below, so it always stays right above that.
        let touch = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.lpszClassName,
            None,
            WS_POPUP,
            0,
            0,
            1,
            1,
            Some(window),
            None,
            Some(instance.into()),
            None,
        )?;

        let brain = Brain::new(Visits::open((setup.visits)()), || post(NEWS));
        let album = Album::new(|| post(NEWS));
        let mut scene = Scene::new(brain, album, (setup.look)(dark()));
        scene.night = (setup.look)(true);
        scene.calm = !motion();
        let seen = Arc::new(Mutex::new(None));
        let (ask, asked) = channel();
        let box_ = seen.clone();
        thread::spawn(move || watch(asked, box_));
        let now = Instant::now();
        let glass = Glass {
            window,
            words: Words::new(setup.fonts)?,
            setup,
            scene,
            sheet: None,
            target: None,
            ears: Vec::new(),
            judged: (HWND::default(), false),
            ask,
            seen,
            asking: false,
            asked: now,
            last_seen: now,
            lively: now,
            settled: now,
            shifting: false,
            input: 0,
            pointer: POINT::default(),
            room: Rect::default(),
            touch,
            reach: None,
            pressed: None,
            down: false,
            lost: None,
            placed: now,
            drawn: now,
            used: now,
            ops: Vec::new(),
            frames: Vec::new(),
            worst: [0.0; 3],
            tally: (now, [0; 3]),
            log: std::env::var_os("RE_ARRANGE_LOG").is_some(),
        };
        GLASS.with(|g| *g.borrow_mut() = Some(glass));
        tray(window, true);

        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(event),
            0,
            0,
            QUIET,
        );
        with(|g| g.follow(front()));
        let result = pump();
        tray(window, false);
        GLASS.with(|g| g.borrow_mut().take());
        result
    }
}

fn with<R>(f: impl FnOnce(&mut Glass) -> R) -> Option<R> {
    // A message can arrive while another is being handled; the outer one then has the word.
    GLASS.with(|g| g.try_borrow_mut().ok()?.as_mut().map(f))
}

unsafe fn pump() -> windows::core::Result<()> {
    let mut message = MSG::default();
    loop {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            if message.message == WM_QUIT {
                return Ok(());
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let (busy, ready, wait) =
            with(|g| (g.active(), g.sheet.as_ref().map(|s| s.ready), g.pause())).unwrap_or_default();
        match (busy, ready) {
            // The next frame is due exactly when the screen can take one.
            (true, Some(ready)) => {
                let woke = MsgWaitForMultipleObjects(Some(&[ready]), false, 100, QS_ALLINPUT);
                if woke == WAIT_OBJECT_0 || woke == WAIT_TIMEOUT {
                    with(Glass::frame);
                }
            }
            (true, None) => {
                with(Glass::frame);
            }
            _ => {
                MsgWaitForMultipleObjects(None, false, wait, QS_ALLINPUT);
                with(Glass::drift);
            }
        }
        with(Glass::beat);
        with(Glass::touch);
    }
}

/// Looks when asked to, on a thread of its own, so a slow file manager never holds up a frame.
fn watch(asked: Receiver<(isize, Host)>, seen: Arc<Mutex<Option<Seen>>>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let Ok(mut eyes) = Eyes::new() else { return };
    while let Ok((window, host)) = asked.recv() {
        let at = Instant::now();
        let view = eyes.look(HWND(window as _), host);
        *seen.lock().unwrap() = Some(Seen {
            view,
            at: Instant::now(),
            took: at.elapsed(),
        });
        post(SEEN);
    }
}

impl Glass {
    fn active(&self) -> bool {
        !self.scene.still()
    }

    /// The embers of an open panel go on drifting for a while, at a slow pace.
    fn drift(&mut self) {
        if self.scene.drifting() && self.drawn.elapsed() >= SLOW {
            self.frame();
        }
    }

    /// Milliseconds to sleep when nothing moves.
    fn pause(&self) -> u32 {
        let wait = match self.target {
            Some(_) if self.lively.elapsed() < LIVELY => 8,
            Some((window, _)) if window == front() => 24,
            Some(_) => 400,
            None => 1000,
        };
        if self.scene.drifting() {
            wait.min(SLOW.as_millis() as u32)
        } else {
            wait
        }
    }

    /// Notices input without hooking the mouse or the keyboard: only that something happened.
    fn beat(&mut self) {
        if self.log {
            self.tally.1[0] += 1;
            if self.tally.0.elapsed() > Duration::from_secs(1) {
                let [woke, looked, drew] = self.tally.1;
                eprintln!("  one second: woke {woke}, looked {looked}, drew {drew}");
                self.tally = (Instant::now(), [0; 3]);
            }
        }
        // Should the news of another window in front ever be missed, this makes up for it.
        let now = front();
        if !now.is_invalid() && (now, unsafe { IsIconic(now) }.as_bool()) != self.judged {
            self.follow(now);
        }
        let Some((window, _)) = self.target else {
            if self.sheet.is_some() && self.scene.empty() && self.used.elapsed() > LINGER {
                self.sheet = None;
            }
            return;
        };
        let front = now == window;
        let input = last_input();
        if input != self.input {
            self.input = input;
            let mut at = POINT::default();
            let _ = unsafe { GetCursorPos(&mut at) };
            if at != self.pointer {
                self.pointer = at;
                if front {
                    self.hover();
                }
            } else if front {
                // Not a movement, so a button, a key or the wheel.
                self.lively = Instant::now();
            }
            let (down, pressed) = left_button();
            if down || pressed {
                self.lively = Instant::now();
            }
            // Pressed again on what is already selected changes nothing in the file
            // manager, but it is still a click.
            if (pressed || (down && !self.down)) && front {
                self.tap();
            }
            self.down = down;
        }
        // A window that comes to the front can be lifted after the news of it was
        // heard. That would leave everything drawn here behind it.
        if !self.shifting && self.placed.elapsed() > Duration::from_millis(40) && !self.on_top() {
            self.fit();
        }
        if self.shifting && self.settled.elapsed() > Duration::from_millis(90) {
            self.shifting = false;
            self.lively = Instant::now();
            self.fit();
        }
        let since = self.asked.elapsed();
        let due = if self.shifting || !front {
            since > Duration::from_secs(4)
        } else if self.lively.elapsed() < LIVELY {
            since > Duration::from_millis(7)
        } else {
            since > Duration::from_millis(1200)
        };
        if due && !self.asking {
            self.look();
        }
    }

    /// The left button went down on the file manager.
    fn tap(&mut self) {
        let mut at = POINT::default();
        let under = unsafe {
            let _ = GetCursorPos(&mut at);
            GetAncestor(WindowFromPoint(at), GA_ROOT)
        };
        if self.target.is_some_and(|t| t.0 == under) {
            self.scene.tap(at.x as f32, at.y as f32);
            self.wake();
        }
    }

    /// Nothing that can be seen lies between this and the file manager.
    fn on_top(&self) -> bool {
        let Some((window, _)) = self.target else { return true };
        let mut above = window;
        while let Ok(next) = unsafe { GetWindow(above, GW_HWNDPREV) } {
            if next == self.window {
                return true;
            }
            if unsafe { IsWindowVisible(next) }.as_bool() && !twin(next) {
                return false;
            }
            above = next;
        }
        false
    }

    fn look(&mut self) {
        if let Some((window, host)) = self.target {
            self.asking = true;
            self.tally.1[1] += 1;
            self.asked = Instant::now();
            let _ = self.ask.send((window.0 as isize, host));
        }
    }

    fn seen(&mut self) {
        self.asking = false;
        let Some(seen) = self.seen.lock().unwrap().take() else {
            return;
        };
        let view = match seen.view {
            Ok(view) => {
                self.lost = None;
                view
            }
            // Busy with a click, it answers again in a moment. Until then all stays as it is.
            Err(Unread) if self.lost.get_or_insert(seen.at).elapsed() < Duration::from_millis(500) => {
                self.lively = Instant::now();
                return;
            }
            Err(Unread) => None,
        };
        let current = self.target.map(|t| t.0 .0 as isize);
        if self.shifting || view.as_ref().is_some_and(|v| Some(v.window) != current) {
            return;
        }
        // The file manager can have a theme of its own.
        if let Some(dark) = view.as_ref().and_then(|v| v.dark) {
            if dark != self.scene.look.dark {
                self.scene.look = (self.setup.look)(dark);
                self.scene.news();
            }
        }
        let since = seen.at.duration_since(self.last_seen).as_secs_f32();
        self.last_seen = seen.at;
        if self.scene.shows(&view) {
            return;
        }
        if self.log {
            eprintln!(
                "seen {} rows, took {:.1} ms",
                view.as_ref().map_or(0, |v| v.rows.len()),
                seen.took.as_secs_f64() * 1e3
            );
        }
        self.lively = self.lively.max(Instant::now() - LIVELY / 3);
        self.scene.see(view, since, &mut self.words);
        self.wake();
    }

    fn wake(&mut self) {
        self.used = Instant::now();
        if self.sheet.is_none() && !self.scene.empty() {
            let size = (self.room.w as u32, self.room.h as u32);
            self.sheet = Sheet::new(self.window, size).ok();
        }
    }

    /// A window came to the front.
    fn follow(&mut self, window: HWND) {
        if window == self.window || window.is_invalid() {
            return;
        }
        let small = unsafe { IsIconic(window) }.as_bool();
        self.judged = (window, small);
        if small {
            return;
        }
        match host(window) {
            Some(host) => {
                if self.target.map(|t| t.0) != Some(window) {
                    self.scene.leave();
                    self.target = Some((window, host));
                    self.deafen();
                    self.ears = listen(window);
                    self.scene.look = (self.setup.look)(dark());
                }
                self.scene.calm = !motion();
                words::set_english((self.setup.english)());
                self.lively = Instant::now();
                self.fit();
                // The very click that brought the window here counts as well.
                if left_button().0 {
                    self.down = true;
                    self.tap();
                }
            }
            // A menu or a dialog of the same program is no reason to put anything away.
            None if self.target.is_some_and(|t| program(t.0) == program(window)) => {}
            None => self.scene.close(),
        }
    }

    fn deafen(&mut self) {
        for ear in self.ears.drain(..) {
            let _ = unsafe { UnhookWinEvent(ear) };
        }
    }

    /// Covers the screen the file manager is on, directly above it and below everything else.
    fn fit(&mut self) {
        let Some((window, _)) = self.target else { return };
        self.placed = Instant::now();
        unsafe {
            let mut frame = RECT::default();
            let size = size_of::<RECT>() as u32;
            if DwmGetWindowAttribute(
                window,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&mut frame as *mut RECT).cast(),
                size,
            )
            .is_err()
            {
                let _ = GetWindowRect(window, &mut frame);
            }
            let screen = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(screen, &mut info);
            let mut room = area(info.rcWork);
            // A window as large as the screen is taken for a game or a film.
            room.h = room.h.min((info.rcMonitor.bottom - info.rcMonitor.top) as f32 - 1.0);
            self.scene.scale = GetDpiForWindow(window) as f32 / 96.0;
            (self.scene.window, self.scene.room, self.room) = (area(frame), room, room);

            let (x, y, w, h) = (room.x as i32, room.y as i32, room.w as i32, room.h as i32);
            let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
            let put = |above, flags| drop(SetWindowPos(self.window, Some(above), x, y, w, h, flags));
            match GetWindow(window, GW_HWNDPREV) {
                Ok(above) if above == self.window => put(HWND_TOP, flags | SWP_NOZORDER),
                Ok(above) if GetWindowLongPtrW(above, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 => put(above, flags),
                // Only topmost windows are above it. Next to one of those this would become
                // topmost itself, and leaving them again puts it above all the others.
                _ => {
                    put(HWND_TOPMOST, flags);
                    put(HWND_NOTOPMOST, flags);
                }
            }
            if let Some(sheet) = &mut self.sheet {
                if sheet.resize((w as u32, h as u32)).is_err() {
                    self.sheet = None;
                }
            }
        }
    }

    /// Something happened to a window.
    fn happened(&mut self, event: u32, window: HWND) {
        let ours = self.target.is_some_and(|t| t.0 == window);
        match event {
            EVENT_SYSTEM_FOREGROUND => self.follow(front()),
            // Windows can go on calling a minimised window the one in front, and then says
            // nothing about that when it comes back. So this keeps listening to it.
            EVENT_SYSTEM_MINIMIZEEND | EVENT_OBJECT_SHOW if self.target.is_none() && window == front() => {
                self.follow(window)
            }
            EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE | EVENT_SYSTEM_MINIMIZESTART if ours => {
                self.target = None;
                self.judged = (window, true);
                self.scene.leave();
                self.used = Instant::now();
            }
            EVENT_OBJECT_LOCATIONCHANGE | EVENT_SYSTEM_MOVESIZESTART if ours => {
                let mut frame = RECT::default();
                let size = size_of::<RECT>() as u32;
                let got = unsafe {
                    DwmGetWindowAttribute(
                        window,
                        DWMWA_EXTENDED_FRAME_BOUNDS,
                        (&mut frame as *mut RECT).cast(),
                        size,
                    )
                };
                // This also fires when only the title changes.
                if got.is_ok() && area(frame) != self.scene.window {
                    self.shifting = true;
                    self.settled = Instant::now();
                    self.scene.hide();
                }
            }
            _ => {}
        }
    }

    fn hover(&mut self) {
        self.scene.point(Some((self.pointer.x as f32, self.pointer.y as f32)));
    }

    /// Keeps what takes the mouse exactly where the panel is.
    fn touch(&mut self) {
        let reach = self.scene.reach();
        if reach == self.reach {
            return;
        }
        self.reach = reach;
        unsafe {
            let _ = match reach {
                Some(at) => SetWindowPos(
                    self.touch,
                    None,
                    at.x.round() as i32,
                    at.y.round() as i32,
                    at.w.round() as i32,
                    at.h.round() as i32,
                    SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
                ),
                None => SetWindowPos(
                    self.touch,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_HIDEWINDOW,
                ),
            };
        }
    }

    fn frame(&mut self) {
        self.tally.1[2] += 1;
        let dt = self.drawn.elapsed().as_secs_f32();
        self.drawn = Instant::now();
        // The first frame after a rest starts from now, not from the last one long ago.
        let dt = if dt > 0.1 { 0.005 } else { dt };
        let begin = Instant::now();
        self.scene.tick(dt);
        self.wake();
        self.scene.draw(&mut self.ops, &mut self.words);
        let thought = begin.elapsed();
        let origin = (self.room.x, self.room.y);
        if let Some(sheet) = &mut self.sheet {
            if sheet.show(&mut self.words, &self.ops, origin).is_err() {
                self.sheet = None;
            }
        }
        // What lies under a resting pointer changes while the list scrolls.
        if self.reach.is_some() {
            self.hover();
        }
        if self.log {
            self.frames.push(dt * 1e3);
            let ms = |d: Duration| d.as_secs_f32() * 1e3;
            self.worst = [
                self.worst[0].max(ms(thought)),
                self.worst[1].max(ms(begin.elapsed() - thought)),
                self.worst[2] + ms(begin.elapsed() - thought),
            ];
            if self.scene.still() {
                self.frames.sort_by(f32::total_cmp);
                let n = self.frames.len();
                let (mid, bad) = (self.frames[n / 2], self.frames[(n * 99 / 100).min(n - 1)]);
                eprintln!(
                    "{n} frames, middle {mid:.2} ms, slowest 1% {bad:.2} ms; most time thinking {:.2}, drawing {:.2}, usually {:.2}",
                    self.worst[0], self.worst[1], self.worst[2] / n as f32
                );
                self.worst = [0.0; 3];
                self.frames.clear();
            }
        }
    }
}

/// Events are delivered here; nothing is loaded into the program they come from.
const QUIET: u32 = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;

/// Asks to hear about one window's program only. For all programs this would
/// include every movement of the mouse, anywhere.
fn listen(window: HWND) -> Vec<HWINEVENTHOOK> {
    let mut program = 0;
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut program)) };
    [
        (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
        (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
    ]
    .map(|(from, to)| unsafe { SetWinEventHook(from, to, None, Some(event), program, thread, QUIET) })
    .into()
}

/// A copy that runs beside this one while it is being tested. Each would forever
/// try to get below the other.
fn twin(window: HWND) -> bool {
    let mut name = [0u16; 32];
    let n = unsafe { GetClassNameW(window, &mut name) } as usize;
    unsafe { name[..n] == *CLASS.as_wide() || name[..n] == *w!("REArrangeTest").as_wide() }
}

/// The window in front.
fn front() -> HWND {
    named().unwrap_or_else(|| unsafe { GetForegroundWindow() })
}

fn program(window: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    id
}

/// When something was last pressed, turned or moved.
fn last_input() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let _ = unsafe { GetLastInputInfo(&mut info) };
    info.dwTime
}

/// Whether the button that selects is down now, and whether it went down since last asked.
fn left_button() -> (bool, bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    let state = unsafe {
        let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
        GetAsyncKeyState(if swapped { VK_RBUTTON } else { VK_LBUTTON }.0 as i32)
    };
    (state < 0, state & 1 != 0)
}

fn area(r: RECT) -> Rect {
    rect(
        r.left as f32,
        r.top as f32,
        (r.right - r.left) as f32,
        (r.bottom - r.top) as f32,
    )
}

unsafe extern "system" fn event(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object == OBJID_WINDOW.0 && child == 0 {
        with(|g| g.happened(event, window));
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        SEEN => drop(with(Glass::seen)),
        NEWS => drop(with(|g| {
            g.scene.news();
            g.wake();
        })),
        WM_SETTINGCHANGE => drop(with(|g| {
            g.scene.look = (g.setup.look)(dark());
            g.scene.calm = !motion();
            g.scene.news();
        })),
        WM_DISPLAYCHANGE => drop(with(|g| g.fit())),
        // The taskbar was started again, or for the first time, and knows of no icon yet.
        _ if message == TASKBAR.load(Relaxed) => tray(window, true),
        TRAY if matches!(l.0 as u32, WM_RBUTTONUP | WM_LBUTTONUP) => menu(window),
        WM_CLOSE => {
            let _ = DestroyWindow(window);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(window, message, w, l),
    }
    LRESULT(0)
}

/// The part of the screen the panel covers.
unsafe extern "system" fn touched(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let here = || {
        let mut at = POINT {
            x: (l.0 & 0xffff) as i16 as i32,
            y: (l.0 >> 16 & 0xffff) as i16 as i32,
        };
        let _ = ClientToScreen(window, &mut at);
        at
    };
    match message {
        WM_MOUSEMOVE => drop(with(|g| {
            g.pointer = here();
            g.input = last_input();
            g.hover();
        })),
        // The file manager stays the one in front.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEWHEEL => drop(with(|g| {
            let notches = (w.0 >> 16) as u16 as i16 as f32 / 120.0;
            if g.log {
                eprintln!("wheel {notches}");
            }
            g.scene.wheel(notches)
        })),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let deed = with(|g| {
                let at = here();
                g.pointer = at;
                g.hover();
                let twice = g.pressed.is_some_and(|(when, was)| {
                    when.elapsed().as_millis() < 450 && (was.x - at.x).abs() < 5 && (was.y - at.y).abs() < 5
                });
                g.pressed = Some((Instant::now(), at));
                if g.log {
                    let spot = g.scene.spot(at.x as f32, at.y as f32);
                    eprintln!("pressed at {},{}: {spot:?}, twice {twice}", at.x, at.y);
                }
                let deed = g.scene.click(at.x as f32, at.y as f32, twice);
                if g.log {
                    eprintln!("  so {deed:?}");
                }
                deed
            });
            match deed {
                Some(Deed::Open(path)) => open(path),
                Some(Deed::Show(path)) => show(path),
                // The pointer may leave the panel while it pulls the bar along.
                Some(Deed::Drag) => drop(SetCapture(window)),
                _ => {}
            }
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            with(|g| g.scene.let_go());
            if message == WM_LBUTTONUP {
                let _ = ReleaseCapture();
            }
        }
        WM_SETCURSOR => {
            let hot = with(|g| g.scene.hot()).unwrap_or_default();
            if let Ok(cursor) = LoadCursorW(None, if hot { IDC_HAND } else { IDC_ARROW }) {
                SetCursor(Some(cursor));
            }
            return LRESULT(1);
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    LRESULT(0)
}

/// Shows where a file is, in the file manager.
fn show(path: PathBuf) {
    let mut place = std::ffi::OsString::from("/select,\"");
    place.push(path);
    place.push("\"");
    thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        ShellExecuteW(
            None,
            None,
            w!("explorer.exe"),
            &HSTRING::from(place.as_os_str()),
            None,
            SW_SHOWNORMAL,
        );
    });
}

fn open(path: PathBuf) {
    thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(path.as_os_str()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    });
}

fn tray(window: HWND, on: bool) {
    unsafe {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            ..Default::default()
        };
        let own = GetModuleHandleW(None)
            .ok()
            .and_then(|m| {
                let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem());
                LoadImageW(Some(m.into()), PCWSTR(1 as _), IMAGE_ICON, size, size, LR_DEFAULTCOLOR).ok()
            })
            .map(|icon| HICON(icon.0));
        data.hIcon = own
            .or_else(|| LoadIconW(None, IDI_APPLICATION).ok())
            .unwrap_or_default();
        for (to, from) in data.szTip.iter_mut().zip("RE Arrange".encode_utf16()) {
            *to = from;
        }
        let _ = Shell_NotifyIconW(if on { NIM_ADD } else { NIM_DELETE }, &data);
    }
}

unsafe fn menu(window: HWND) {
    const OPEN: usize = 1;
    const START: usize = 2;
    const STOP: usize = 3;
    let Some((starts, start, off)) = with(|g| {
        words::set_english((g.setup.english)());
        (
            (g.setup.starts_with_windows)(),
            g.setup.start_with_windows,
            g.setup.turned_off,
        )
    }) else {
        return;
    };
    let Ok(menu) = CreatePopupMenu() else { return };
    let add = |flags, id, text: &str| drop(AppendMenuW(menu, flags, id, &HSTRING::from(text)));
    add(
        MF_STRING,
        OPEN,
        words::t("افتح نافذة RE Arrange", "Open the RE Arrange window"),
    );
    add(
        if starts { MF_CHECKED } else { MF_STRING },
        START,
        words::t("تشتغل مع ويندوز", "Start with Windows"),
    );
    add(MF_SEPARATOR, 0, "");
    add(MF_STRING, STOP, words::t("وقّف الأرقام", "Turn the numbers off"));
    let mut at = POINT::default();
    let _ = GetCursorPos(&mut at);
    let _ = SetForegroundWindow(window);
    let layout = if words::english() { TPM_LEFTALIGN } else { TPM_LAYOUTRTL };
    let chosen = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | layout,
        at.x,
        at.y,
        None,
        window,
        None,
    );
    let _ = DestroyMenu(menu);
    match chosen.0 as usize {
        OPEN => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).spawn();
            }
        }
        START => start(!starts),
        STOP => {
            off();
            let _ = DestroyWindow(window);
        }
        _ => {}
    }
}

/// Whether programs should be dark, as chosen in Windows settings.
fn dark() -> bool {
    let (mut light, mut size) = (1u32, 4u32);
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let out = Some((&mut light as *mut u32).cast());
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            out,
            Some(&mut size),
        );
    }
    light == 0
}

fn motion() -> bool {
    let mut on = BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut on as *mut BOOL).cast()),
            Default::default(),
        );
    }
    on.as_bool()
}
