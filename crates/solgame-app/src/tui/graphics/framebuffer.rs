//! Linux-only experimental bridge for the *whole* existing window renderer.
//! No second game/controller, no terminal-specific menus/dialogs. The GUI
//! has a private X11 display; this layer only transfers its pixels
//! and translates terminal input. The opt-in GPU source uses a hardware EGL
//! pbuffer and direct request/reply pixel transfer; Xvfb supplies only input
//! events in that mode, while the known software path remains available.
use super::{viewport, FontSize, Graphics, ProtocolType};
mod baseline;
mod contract;
use baseline::BaselineOutput;
use contract::{
    FrameOutput, FrameSource, InputSink, KeyStroke, OffscreenSession, PixelLayout, Projection,
    QueuedInput, RawFrame, Result, VirtualInput, MAX_H, MAX_W,
};
mod gpu;
use gpu::{GpuFrames, GpuListener};
mod tiles;
use ratatui::{
    crossterm::{
        cursor::{Hide, Show},
        event::{
            self, DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture,
            Event, KeyCode, KeyModifiers, MouseButton, MouseEventKind,
        },
        execute,
        terminal::{disable_raw_mode, LeaveAlternateScreen},
    },
    layout::Rect,
    DefaultTerminal,
};
use std::{
    cell::Cell,
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::process::CommandExt,
    os::unix::{
        fs::{DirBuilderExt, FileExt, OpenOptionsExt},
        net::UnixStream,
    },
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};
use tiles::TiledOutput;
use x11rb::{
    connection::Connection,
    protocol::{
        damage, shm,
        xproto::{
            self, AtomEnum, ConfigureWindowAux, ConnectionExt as _, ImageFormat, ImageOrder,
            InputFocus, MapState, Window,
        },
        xtest, Event as XEvent,
    },
    rust_connection::{DefaultStream, RustConnection},
};

const FRAME_TIME: Duration = Duration::from_millis(33); // at most ~30 latest-frame reads/s
const KEY_HOLD: Duration = Duration::from_millis(45); // GUI observes press and modifiers in a real frame
/// For a busy window to draw its first frame, or to save and exit.
const STOP_TIME: Duration = Duration::from_secs(10);
const AUTH_NAME: &[u8] = b"MIT-MAGIC-COOKIE-1";

// Holds only what the hidden window's display needs. Saves, history and settings
// are the player's own, as in a second window of Solgame.
struct PrivateDir(PathBuf);
impl PrivateDir {
    fn new() -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "solgame-offscreen-{}-{:016x}",
            std::process::id(),
            solgame_app::platform::random()
        ));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        let owned = Self(path);
        fs::DirBuilder::new()
            .mode(0o700)
            .create(owned.0.join("run"))?;
        Ok(owned)
    }
    fn file(&self, name: &str) -> io::Result<File> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(self.0.join(name))
    }
}
impl Drop for PrivateDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The Xauthority binary format is big-endian length-prefixed fields. A
/// FamilyWild entry with empty address/display works for the one fresh display
/// selected by -displayfd, unknown before startup. Random auth stays private.
fn authority(cookie: &[u8; 16]) -> Vec<u8> {
    let mut data = u16::MAX.to_be_bytes().to_vec();
    for value in [&[][..], &[][..], AUTH_NAME, &cookie[..]] {
        data.extend((value.len() as u16).to_be_bytes());
        data.extend(value);
    }
    data
}

struct OwnedProcess(Child);
impl OwnedProcess {
    fn finished(&mut self) -> io::Result<bool> {
        Ok(self.0.try_wait()?.is_some())
    }
}
impl Drop for OwnedProcess {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

fn symbol(key: KeyCode) -> Option<u32> {
    Some(match key {
        KeyCode::Char(c) if c.is_ascii() => u32::from(c),
        KeyCode::Backspace => 0xff08,
        KeyCode::Tab | KeyCode::BackTab => 0xff09,
        KeyCode::Enter => 0xff0d,
        KeyCode::Esc => 0xff1b,
        KeyCode::Delete => 0xffff,
        KeyCode::Home => 0xff50,
        KeyCode::Left => 0xff51,
        KeyCode::Up => 0xff52,
        KeyCode::Right => 0xff53,
        KeyCode::Down => 0xff54,
        KeyCode::PageUp => 0xff55,
        KeyCode::PageDown => 0xff56,
        KeyCode::End => 0xff57,
        KeyCode::Insert => 0xff63,
        KeyCode::F(n @ 1..=12) => 0xffbd + u32::from(n),
        _ => return None,
    })
}
struct KeyMap {
    first: u8,
    columns: usize,
    symbols: Vec<u32>,
}
impl KeyMap {
    fn find(&self, symbol: u32) -> Option<(u8, bool)> {
        if self.columns == 0 {
            return None;
        }
        self.symbols
            .chunks_exact(self.columns)
            .enumerate()
            .find_map(|(i, row)| {
                row.iter()
                    .take(2)
                    .position(|&s| s == symbol)
                    .map(|level| (self.first + i as u8, level == 1))
            })
    }
    fn modifiers(&self, modifiers: KeyModifiers, implicit_shift: bool) -> Option<Vec<u8>> {
        let mut keys = Vec::with_capacity(3);
        for (necessary, sym) in [
            (
                implicit_shift || modifiers.contains(KeyModifiers::SHIFT),
                0xffe1,
            ),
            (modifiers.contains(KeyModifiers::CONTROL), 0xffe3),
            (modifiers.contains(KeyModifiers::ALT), 0xffe9),
        ] {
            if necessary {
                keys.push(self.find(sym)?.0);
            }
        }
        Some(keys)
    }
    fn keys(&self, event: KeyStroke) -> Option<Vec<u8>> {
        let (key, implicit_shift) = self.find(symbol(event.code)?)?;
        let mut keys = self.modifiers(
            event.modifiers,
            implicit_shift || event.code == KeyCode::BackTab,
        )?;
        keys.push(key);
        Some(keys)
    }
}

/// Exactly one GUI child and one authenticated X server. No calls to the
/// user's DISPLAY. Child stdin is a lifeline pipe: on parent death EOF makes
/// the private GUI exit; Xvfb -terminate exits after the last client leaves.
/// Memory the private display copies a frame into, and the file to read it from.
/// A frame through the socket takes several times longer.
struct SharedImage {
    segment: shm::Seg,
    file: File,
}
impl SharedImage {
    fn new(conn: &RustConnection) -> Result<Self> {
        shm::query_version(conn)?.reply()?;
        let segment = conn.generate_id()?;
        let size = u32::from(MAX_W) * u32::from(MAX_H) * 4;
        let made = shm::create_segment(conn, segment, size, false)?.reply()?;
        let file = File::from(made.shm_fd);
        Ok(Self { segment, file })
    }
    fn read(&self, conn: &RustConnection, window: Window, (w, h): (u16, u16)) -> Result<Vec<u8>> {
        let format = ImageFormat::Z_PIXMAP.into();
        let size = shm::get_image(conn, window, 0, 0, w, h, u32::MAX, format, self.segment, 0)?
            .reply()?
            .size;
        let expected = usize::from(w) * usize::from(h) * 4;
        if size as usize != expected {
            return Err("unexpected size of a shared frame".into());
        }
        let mut bytes = vec![0; expected];
        self.file.read_exact_at(&mut bytes, 0)?;
        Ok(bytes)
    }
}
/// Tells of every frame the window has drawn, so that others are not read.
fn watch_frames(conn: &RustConnection, window: Window) -> Result<damage::Damage> {
    damage::query_version(conn, 1, 1)?.reply()?;
    let watch = conn.generate_id()?;
    damage::create(conn, watch, window, damage::ReportLevel::NON_EMPTY)?.check()?;
    Ok(watch)
}

struct PrivateGui {
    conn: RustConnection,
    root: Window,
    window: Window,
    pixels: (u16, u16),
    order: ImageOrder,
    keys: KeyMap,
    queue: VecDeque<QueuedInput>,
    next_input_at: Instant,
    held_keys: Vec<u8>,
    release_at: Option<Instant>,
    held_mouse: Vec<u8>,
    mouse_modifiers: Vec<u8>,
    focused: bool,
    gpu: Option<GpuFrames>,
    /// Without these two, frames come through the socket, and all of them are read.
    shared: Option<SharedImage>,
    watch: Option<damage::Damage>,
    /// The window has drawn since the last frame that was read.
    drawn: Cell<bool>,
    child: OwnedProcess,
    lifeline: Option<ChildStdin>,
    _server: OwnedProcess,
    _files: PrivateDir,
}
impl PrivateGui {
    fn start(
        pixels: (u16, u16),
        use_gpu: bool,
        font: FontSize,
        stop: &StopSignals,
    ) -> Result<Self> {
        let files = PrivateDir::new()?;
        // The socket lives inside the private mode-0700 directory, is
        // used only by the owned child, and never listens on the network.
        let gpu_socket = files.0.join("frame.sock");
        let listener = if use_gpu {
            Some(GpuListener::bind(&gpu_socket)?)
        } else {
            None
        };
        let mut cookie = [0; 16];
        File::open("/dev/urandom")?.read_exact(&mut cookie)?;
        files.file("authority")?.write_all(&authority(&cookie))?;
        let screen = format!("{MAX_W}x{MAX_H}x24");
        // The window limits its cards by their real size. The terminal does not
        // tell the density, but a line of text is mostly about 4.5 mm high.
        let dpi = (f32::from(font.height) * 25.4 / 4.5).clamp(96., 300.) as u16;
        let dpi = dpi.to_string();
        let mut server = OwnedProcess(
            Command::new("Xvfb")
                .args([
                    "-displayfd",
                    "1",
                    "-screen",
                    "0",
                    &screen,
                    "-dpi",
                    &dpi,
                    "-nolisten",
                    "tcp",
                    "-terminate",
                    "-auth",
                ])
                .arg(files.0.join("authority"))
                // A closed terminal signals its whole group. These two must live
                // until the deal is saved.
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(files.file("xvfb.log")?)
                .spawn()
                .map_err(|error| match error.kind() {
                    io::ErrorKind::NotFound => io::Error::other("Xvfb is not installed"),
                    _ => error,
                })?,
        );
        let stdout = server.0.stdout.take().ok_or("no Xvfb display pipe")?;
        let (send, recv) = mpsc::sync_channel(1);
        thread::Builder::new().spawn(move || {
            let mut s = String::new();
            let result = BufReader::new(stdout.take(32)).read_line(&mut s).map(|_| s);
            let _ = send.send(result);
        })?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let display = loop {
            stop.check_start()?;
            match recv.recv_timeout(Duration::from_millis(50)) {
                Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
                answer => break answer??,
            }
        };
        let display: u16 = display.trim().parse()?;
        let socket = UnixStream::connect(format!("/tmp/.X11-unix/X{display}"))?;
        let (stream, _) = DefaultStream::from_unix_stream(socket)?;
        let conn = RustConnection::connect_to_stream_with_auth_info(
            stream,
            0,
            AUTH_NAME.to_vec(),
            cookie.to_vec(),
        )?;
        xtest::get_version(&conn, 2, 2)?.reply()?;
        let screen = &conn.setup().roots[0];
        let root = screen.root;
        if server.finished()?
            || (screen.width_in_pixels, screen.height_in_pixels) != (MAX_W, MAX_H)
            || screen.root_depth != 24
        {
            return Err("private display dimensions or depth differ".into());
        }
        let visual = screen
            .allowed_depths
            .iter()
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == screen.root_visual)
            .ok_or("no root visual")?;
        let masks = [visual.red_mask, visual.green_mask, visual.blue_mask];
        if masks != [0x00ff0000, 0x0000ff00, 0x000000ff]
            || !conn
                .setup()
                .pixmap_formats
                .iter()
                .any(|f| f.depth == 24 && f.bits_per_pixel == 32 && f.scanline_pad == 32)
        {
            return Err("unsupported private X11 visual".into());
        }
        let order = conn.setup().image_byte_order;
        let first = conn.setup().min_keycode;
        let map = conn
            .get_keyboard_mapping(first, conn.setup().max_keycode - first + 1)?
            .reply()?;
        let keys = KeyMap {
            first,
            columns: map.keysyms_per_keycode.into(),
            symbols: map.keysyms,
        };
        let mut command = Command::new(std::env::current_exe()?);
        // Forward only gameplay CLI options, never arbitrary terminal flags.
        let mut args = std::env::args_os().skip(1);
        while let Some(arg) = args.next() {
            if arg == "--seed" {
                if let Some(value) = args.next() {
                    if value.to_str().and_then(|v| v.parse::<u64>().ok()).is_some() {
                        command.arg(arg).arg(value);
                    } else {
                        return Err("invalid --seed for full GUI terminal".into());
                    }
                } else {
                    return Err("missing --seed value for full GUI terminal".into());
                }
            } else if arg == "--reduced-motion" {
                command.arg(arg);
            }
        }
        command
            .env("DISPLAY", format!(":{display}"))
            .env("XAUTHORITY", files.0.join("authority"))
            .env("SOLGAME_PRIVATE_GUI_CHILD", "1")
            .env(
                "SOLGAME_PRIVATE_GUI_SIZE",
                format!("{}x{}", pixels.0, pixels.1),
            )
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env("NO_AT_BRIDGE", "1")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env_remove("SESSION_MANAGER")
            .env_remove("SSH_AUTH_SOCK")
            .env_remove("TMUX")
            .env_remove("STY")
            .env_remove("HERDR_SESSION")
            .env_remove("HERDR_PANE_ID")
            .env_remove("HERDR_ENV")
            .env_remove("HERDR_SOCKET_PATH");
        // Change only this child's environment, not host driver settings.
        if use_gpu {
            command
                .env("MINIQUAD_OFFSCREEN_FRAME_SOCKET", &gpu_socket)
                .env("EGL_PLATFORM", "surfaceless")
                .env_remove("LIBGL_ALWAYS_SOFTWARE");
        } else {
            command.env_remove("MINIQUAD_OFFSCREEN_FRAME_SOCKET");
        }
        command.env("XDG_RUNTIME_DIR", files.0.join("run"));
        let mut child = OwnedProcess(
            command
                .process_group(0)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(files.file("gui.log")?)
                .spawn()?,
        );
        let mut lifeline = child.0.stdin.take().ok_or("no private GUI lifeline")?;
        let deadline = Instant::now() + Duration::from_secs(12);
        let window = loop {
            stop.check_start()?;
            if child.finished()? {
                return Err("private GUI exited before drawing".into());
            }
            let children = conn.query_tree(root)?.reply()?.children;
            let mut candidates = Vec::new();
            for id in children {
                let a = conn.get_window_attributes(id)?.reply()?;
                if a.map_state == MapState::VIEWABLE
                    && conn
                        .get_property(false, id, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)?
                        .reply()?
                        .value
                        .split(|&v| v == 0)
                        .any(|s| s == b"Solgame")
                {
                    candidates.push(id);
                }
            }
            if candidates.len() == 1 {
                break candidates[0];
            }
            if candidates.len() > 1 || Instant::now() >= deadline {
                return Err("could not uniquely identify private Solgame window".into());
            }
            thread::sleep(Duration::from_millis(30));
        };
        conn.configure_window(
            window,
            &ConfigureWindowAux::new()
                .x(0)
                .y(0)
                .width(u32::from(pixels.0))
                .height(u32::from(pixels.1)),
        )?
        .check()?;
        let bounds = conn.get_geometry(window)?.reply()?;
        if (bounds.x, bounds.y, bounds.width, bounds.height) != (0, 0, pixels.0, pixels.1) {
            return Err("private GUI does not fill the framebuffer".into());
        }
        conn.set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME)?
            .check()?;
        if conn.get_input_focus()?.reply()?.focus != window {
            return Err("private GUI could not receive focus".into());
        }
        let gpu = match listener {
            Some(listener) => Some(listener.accept(&mut child)?),
            None => None,
        };
        // Nothing of the player's was read or changed until now, so the child
        // could be killed. From here it must be asked to stop.
        lifeline.write_all(b"g")?;
        let shared = SharedImage::new(&conn).ok();
        let watch = watch_frames(&conn, window).ok();
        let mut gui = Self {
            conn,
            root,
            window,
            pixels,
            order,
            keys,
            queue: VecDeque::new(),
            next_input_at: Instant::now(),
            held_keys: Vec::new(),
            release_at: None,
            held_mouse: Vec::new(),
            mouse_modifiers: Vec::new(),
            focused: true,
            gpu,
            shared,
            watch,
            drawn: Cell::new(true),
            child,
            lifeline: Some(lifeline),
            _server: server,
            _files: files,
        };
        // Check real hardware readback before any game is shown.
        if gui.gpu.is_some() {
            if let Err(error) = gui.first_frame(stop) {
                gui.stop_child();
                return Err(error);
            }
        }
        Ok(gui)
    }
    fn first_frame(&mut self, stop: &StopSignals) -> Result<RawFrame> {
        let deadline = Instant::now() + STOP_TIME;
        loop {
            stop.check_start()?;
            if let Some(frame) = self.capture()?.filter(|frame| !frame.is_blank()) {
                return Ok(frame);
            }
            if self.child.finished()? || Instant::now() >= deadline {
                return Err("the window drew nothing".into());
            }
            thread::sleep(Duration::from_millis(30));
        }
    }
    // Resize the same actual GUI window within the bounded private Xvfb
    // display. Its controller, deal, dialogs and real layout all survive.
    fn resize_window(&mut self, pixels: (u16, u16)) -> Result<()> {
        // The terminal starts over with an empty screen.
        self.drawn.set(true);
        if self.pixels == pixels {
            return Ok(());
        }
        self.conn
            .configure_window(
                self.window,
                &ConfigureWindowAux::new()
                    .x(0)
                    .y(0)
                    .width(u32::from(pixels.0))
                    .height(u32::from(pixels.1)),
            )?
            .check()?;
        let bounds = self.conn.get_geometry(self.window)?.reply()?;
        if (bounds.x, bounds.y, bounds.width, bounds.height) != (0, 0, pixels.0, pixels.1) {
            return Err("private GUI rejected resize".into());
        }
        self.pixels = pixels;
        self.wake();
        Ok(())
    }

    fn send(&self, event: u8, id: u8, at: (i16, i16)) -> Result<()> {
        xtest::fake_input(
            &self.conn,
            event,
            id,
            x11rb::CURRENT_TIME,
            self.root,
            at.0,
            at.1,
            0,
        )?
        .check()?;
        self.wake();
        Ok(())
    }
    /// The window sleeps between frames when nothing goes on (`frame_pacing`). One
    /// that has exited is found by its exit status.
    fn wake(&self) {
        if let Some(mut lifeline) = self.lifeline.as_ref() {
            let _ = lifeline.write_all(b"w");
        }
    }
    fn release_keys(&mut self) -> Result<()> {
        for id in std::mem::take(&mut self.held_keys).into_iter().rev() {
            if !self.mouse_modifiers.contains(&id) {
                self.send(xproto::KEY_RELEASE_EVENT, id, (0, 0))?;
            }
        }
        self.release_at = None;
        Ok(())
    }
    fn mouse_modifiers(&mut self, modifiers: KeyModifiers) -> Result<()> {
        self.release_mouse_modifiers()?;
        if let Some(keys) = self.keys.modifiers(modifiers, false) {
            for id in &keys {
                if !self.held_keys.contains(id) {
                    self.send(xproto::KEY_PRESS_EVENT, *id, (0, 0))?;
                }
            }
            self.mouse_modifiers = keys;
        }
        Ok(())
    }
    fn release_mouse_modifiers(&mut self) -> Result<()> {
        for id in std::mem::take(&mut self.mouse_modifiers).into_iter().rev() {
            if !self.held_keys.contains(&id) {
                self.send(xproto::KEY_RELEASE_EVENT, id, (0, 0))?;
            }
        }
        Ok(())
    }
    fn set_focus(&mut self, focused: bool) -> Result<()> {
        if self.focused != focused {
            if !focused {
                self.cancel()?;
            }
            self.conn
                .set_input_focus(
                    InputFocus::PARENT,
                    if focused { self.window } else { self.root },
                    x11rb::CURRENT_TIME,
                )?
                .check()?;
            self.focused = focused;
            self.wake();
        }
        Ok(())
    }
    fn pointer(&self, at: (i16, i16)) -> Result<()> {
        self.send(xproto::MOTION_NOTIFY_EVENT, 0, at)
    }
    /// What the window could not save. Its messages are deleted with its files.
    fn unsaved(&self) -> Vec<String> {
        let log = fs::read(self._files.0.join("gui.log")).unwrap_or_default();
        String::from_utf8_lossy(&log)
            .lines()
            .filter(|line| line.starts_with("Could not save") || line.starts_with("Could not keep"))
            .map(str::to_owned)
            .collect()
    }
    fn stop_child(&mut self) {
        if self.child.finished().unwrap_or(true) {
            return;
        }
        // The window saves the deal and exits when this closes.
        self.lifeline = None;
        let end = Instant::now() + STOP_TIME;
        while Instant::now() < end && !self.child.finished().unwrap_or(true) {
            thread::sleep(Duration::from_millis(30));
        }
        // OwnedProcess drops and waits on timeout; no detached GUI restart.
    }
}
impl FrameSource for PrivateGui {
    fn capture(&self) -> Result<Option<RawFrame>> {
        if let Some(gpu) = &self.gpu {
            // The real GUI rendered into a hardware pbuffer. No X11 image
            // request/copy/conversion on this path.
            return gpu.capture(self.pixels);
        }
        while let Some(event) = self.conn.poll_for_event()? {
            if let (XEvent::DamageNotify(_), Some(watch)) = (event, self.watch) {
                // Before reading, so that a frame drawn meanwhile counts as new.
                damage::subtract(&self.conn, watch, x11rb::NONE, x11rb::NONE)?;
                self.drawn.set(true);
            }
        }
        if self.watch.is_some() && !self.drawn.replace(false) {
            return Ok(None);
        }
        // A fresh private X server contains this one verified window. Read its
        // drawable, never the host root or an arbitrary window.
        let (w, h) = self.pixels;
        let bytes = match &self.shared {
            Some(shared) => shared.read(&self.conn, self.window, self.pixels)?,
            None => {
                self.conn
                    .get_image(ImageFormat::Z_PIXMAP, self.window, 0, 0, w, h, u32::MAX)?
                    .reply()?
                    .data
            }
        };
        let layout = if self.order == ImageOrder::LSB_FIRST {
            PixelLayout::BgrxTopDown
        } else {
            PixelLayout::XrgbTopDown
        };
        RawFrame::new(self.pixels, layout, bytes).map(Some)
    }
}
fn button(b: MouseButton) -> u8 {
    match b {
        MouseButton::Left => 1,
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
    }
}
impl InputSink for PrivateGui {
    fn tick(&mut self) -> Result<()> {
        if self.release_at.is_some_and(|at| Instant::now() >= at) {
            self.release_keys()?;
        }
        // Never let a queued drag's source Down, motion and destination Up
        // collapse into one native GUI frame. Macroquad handles clicks in a
        // single frame, but needs the source press observed before a drag.
        // The small dwell is enforced across every ordered key/button edge
        // and held-pointer motion, even when terminal input arrives in a burst.
        while self.held_keys.is_empty() && Instant::now() >= self.next_input_at {
            let Some(input) = self.queue.pop_front() else {
                break;
            };
            let paced = match input {
                QueuedInput::Key(event) => {
                    if let Some(keys) = self.keys.keys(event) {
                        for id in &keys {
                            if !self.mouse_modifiers.contains(id) {
                                self.send(xproto::KEY_PRESS_EVENT, *id, (0, 0))?;
                            }
                        }
                        self.held_keys = keys;
                        self.release_at = Some(Instant::now() + KEY_HOLD);
                        true
                    } else {
                        false
                    }
                }
                QueuedInput::Pointer(mouse) => {
                    let at = mouse.at;
                    self.pointer(at)?;
                    match mouse.kind {
                        MouseEventKind::Down(b) => {
                            if self.held_mouse.is_empty() {
                                self.mouse_modifiers(mouse.modifiers)?;
                            }
                            let b = button(b);
                            if !self.held_mouse.contains(&b) {
                                self.send(xproto::BUTTON_PRESS_EVENT, b, at)?;
                                self.held_mouse.push(b);
                            }
                            true
                        }
                        MouseEventKind::Up(b) => {
                            let b = button(b);
                            if self.held_mouse.contains(&b) {
                                self.send(xproto::BUTTON_RELEASE_EVENT, b, at)?;
                                self.held_mouse.retain(|&v| v != b);
                                if self.held_mouse.is_empty() {
                                    self.release_mouse_modifiers()?;
                                }
                            }
                            true
                        }
                        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                            let b = if mouse.kind == MouseEventKind::ScrollUp {
                                4
                            } else {
                                5
                            };
                            self.send(xproto::BUTTON_PRESS_EVENT, b, at)?;
                            self.send(xproto::BUTTON_RELEASE_EVENT, b, at)?;
                            true
                        }
                        MouseEventKind::Drag(_) | MouseEventKind::Moved => {
                            !self.held_mouse.is_empty()
                        }
                        _ => false,
                    }
                }
            };
            if paced {
                self.next_input_at = Instant::now() + KEY_HOLD;
            }
        }
        Ok(())
    }
    fn event(&mut self, input: VirtualInput) -> Result<()> {
        let input = match input {
            VirtualInput::Focus(focused) => return self.focus(focused),
            _ if !self.focused => return Ok(()),
            VirtualInput::Action(input) => input,
            VirtualInput::Outside => {
                let pressed = |input: &QueuedInput| matches!(input, QueuedInput::Pointer(p) if matches!(p.kind, MouseEventKind::Down(_)));
                if !self.held_mouse.is_empty() || self.queue.iter().any(pressed) {
                    self.cancel()?;
                }
                return Ok(());
            }
            VirtualInput::ProjectionChanged => return self.cancel(),
        };
        // Each motion of a held button waits a frame, so keep the first and the
        // latest: the first shows that it was a drag, even back to where it began.
        let drag = |input: &QueuedInput| matches!(input, QueuedInput::Pointer(p) if matches!(p.kind, MouseEventKind::Drag(_)));
        let waiting = self
            .queue
            .iter()
            .rev()
            .take_while(|input| drag(input))
            .count();
        if drag(&input) && waiting > 1 {
            self.queue.pop_back();
        }
        // A held key and a wheel come faster than frames. Keep up with them
        // instead of going on after the player has stopped.
        let repeats = self.queue.iter().rev().take_while(|old| **old == input);
        if input.repeats() && repeats.count() > 1 {
            return self.tick();
        }
        // Bounded FIFO. Preserve an excursion and return during a fast drag.
        // On overload cancel rather than perform a late unintended move.
        if self.queue.len() >= 256 {
            self.cancel()?;
            return Ok(());
        }
        self.queue.push_back(input);
        self.tick()
    }
    fn cancel(&mut self) -> Result<()> {
        self.queue.clear();
        self.next_input_at = Instant::now();
        if self.held_mouse.is_empty()
            && self.held_keys.is_empty()
            && self.mouse_modifiers.is_empty()
        {
            return Ok(());
        }
        // Focus loss is an existing GUI gesture-cancellation condition. Give
        // the window a frame to observe it before releasing buttons away from
        // the game and restoring focus. No accidental drop on a stale board.
        self.conn
            .set_input_focus(InputFocus::PARENT, self.root, x11rb::CURRENT_TIME)?
            .check()?;
        self.conn.flush()?;
        thread::sleep(KEY_HOLD);
        self.release_keys()?;
        // Away from every pile, in case the window has not drawn a frame yet.
        self.pointer((0, 0))?;
        for b in std::mem::take(&mut self.held_mouse) {
            self.send(xproto::BUTTON_RELEASE_EVENT, b, (0, 0))?;
        }
        self.release_mouse_modifiers()?;
        if self.focused {
            self.conn
                .set_input_focus(InputFocus::PARENT, self.window, x11rb::CURRENT_TIME)?
                .check()?;
        }
        Ok(())
    }
}

impl OffscreenSession for PrivateGui {
    fn resize(&mut self, pixels: (u16, u16)) -> Result<()> {
        self.resize_window(pixels)
    }
    fn focus(&mut self, focused: bool) -> Result<()> {
        self.set_focus(focused)
    }
    fn exit_status(&mut self) -> io::Result<Option<std::process::ExitStatus>> {
        self.child.0.try_wait()
    }
    fn shutdown(&mut self) {
        self.stop_child();
    }
}

/// Make ordinary interrupt/hangup/termination unwind the owned process and
/// terminal guards. SIGKILL cannot be caught; the child's lifeline still
/// prevents it continuing to play after a dead parent.
struct StopSignals {
    flag: Arc<AtomicBool>,
    /// The signals stop the program again, for the text mode after a failed start.
    done: Arc<AtomicBool>,
    ids: Vec<signal_hook::SigId>,
}
impl StopSignals {
    fn new() -> io::Result<Self> {
        use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGTERM};
        let mut stop = Self {
            flag: Arc::new(AtomicBool::new(false)),
            done: Arc::new(AtomicBool::new(false)),
            ids: Vec::new(),
        };
        for sig in [SIGHUP, SIGINT, SIGTERM] {
            // Stays registered: signal-hook cannot put the default action back.
            signal_hook::flag::register_conditional_default(sig, Arc::clone(&stop.done))?;
            stop.ids
                .push(signal_hook::flag::register(sig, Arc::clone(&stop.flag))?);
        }
        Ok(stop)
    }
    fn requested(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }
    /// Before the event loop, where nothing else reads the keys: Ctrl+C also stops.
    fn check_start(&self) -> Result<()> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let at_once = Timespec::default();
        let stdin = io::stdin();
        let mut keys = [0; 256];
        while poll(&mut [PollFd::new(&stdin, PollFlags::IN)], Some(&at_once))
            .is_ok_and(|ready| ready > 0)
        {
            let Ok(count @ 1..) = rustix::io::read(&stdin, &mut keys) else {
                break;
            };
            tiles::note_focus(&keys[..count]);
            if keys[..count].contains(&3) {
                self.flag.store(true, Ordering::Relaxed);
            }
        }
        if self.requested() {
            return Err("stopped while the window was starting".into());
        }
        Ok(())
    }
}
impl Drop for StopSignals {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
        for id in self.ids.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}

/// Ratatui's own `clear` asks where the cursor is, and fails when the answer is
/// slow because pictures are still on their way.
fn clear_screen(terminal: &mut DefaultTerminal) -> io::Result<()> {
    use ratatui::backend::{Backend, ClearType};
    terminal.backend_mut().clear_region(ClearType::All)?;
    // Both buffers are empty now, so the next draw writes everything.
    terminal.swap_buffers();
    Ok(())
}

struct TerminalGuard {
    terminal: DefaultTerminal,
}
impl TerminalGuard {
    fn new() -> Result<Self> {
        let terminal = ratatui::try_init()?;
        let guard = Self { terminal };
        execute!(io::stdout(), EnableMouseCapture, EnableFocusChange, Hide)?;
        Ok(guard)
    }
    fn area(&self) -> Result<Rect> {
        let size = self.terminal.size()?;
        Ok(Rect::new(0, 0, size.width, size.height))
    }
}
/// Kitty's direct graphics path hides the cursor outside Ratatui's drawing
/// state. Restore it explicitly on the shell screen, not the alternate screen:
/// leaving that screen may itself change the terminal's cursor visibility.
fn restore_shell_screen(out: &mut impl Write) -> io::Result<()> {
    let screen = execute!(out, LeaveAlternateScreen);
    // Attempt this even if leaving the alternate screen failed.
    let cursor = execute!(out, Show);
    screen.and(cursor)
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), DisableMouseCapture, DisableFocusChange);
        let _ = clear_screen(&mut self.terminal);
        // Match Ratatui's raw-mode restoration order, then explicitly show the
        // cursor in the shell even when only direct Kitty placements were used.
        let raw = disable_raw_mode();
        let screen = restore_shell_screen(&mut io::stdout());
        if let Err(error) = raw.and(screen) {
            // `eprintln!` panics when the terminal was closed, and that would
            // leave the hidden window's files behind.
            let _ = writeln!(io::stderr(), "Failed to restore terminal: {error}");
        }
    }
}

#[derive(Default)]
struct Stats {
    read: u64,
    sent: u64,
    unchanged: u64,
    wire_bytes: u64,
    dirty_tiles: u64,
    total_tiles: u64,
    read_time: Duration,
    present_time: Duration,
}
enum Images {
    Dirty(TiledOutput),
    Baseline(BaselineOutput),
}
impl Images {
    fn period(&self) -> Duration {
        match self {
            Self::Dirty(_) => FRAME_TIME,
            Self::Baseline(_) => Duration::from_millis(100),
        }
    }
    fn ready(&self) -> bool {
        match self {
            Self::Dirty(images) => images.ready(),
            Self::Baseline(images) => images.ready(),
        }
    }
    fn projection(&self, area: Rect, font: FontSize) -> Option<Projection> {
        match self {
            Self::Dirty(_) => Projection::initial(area, font),
            Self::Baseline(_) => Projection::baseline(area, font),
        }
    }
    fn clear(&mut self) -> Result<()> {
        match self {
            Self::Dirty(images) => images.clear(&mut io::stdout().lock())?,
            Self::Baseline(images) => images.clear()?,
        }
        Ok(())
    }
}
struct KittyOutput<'a> {
    terminal: &'a mut TerminalGuard,
    images: Images,
    stats: Stats,
}
impl KittyOutput<'_> {
    fn record(&mut self, update: tiles::Update, now: Instant) {
        self.stats.total_tiles += update.total_tiles as u64;
        if update.tiles == 0 {
            self.stats.unchanged += 1;
        } else {
            self.stats.sent += 1;
            self.stats.dirty_tiles += update.tiles as u64;
            self.stats.wire_bytes += update.bytes as u64;
            self.stats.present_time += now.elapsed();
        }
    }
    fn checked_first(&mut self, frame: RawFrame, projection: Projection) -> Result<()> {
        let now = Instant::now();
        if let Images::Dirty(images) = &mut self.images {
            let update = images.present_checked(&mut io::stdout().lock(), frame, projection)?;
            self.record(update, now);
        }
        Ok(())
    }
    fn forget(&mut self) -> Result<()> {
        self.images.clear()?;
        clear_screen(&mut self.terminal.terminal)?;
        Ok(())
    }
}
impl FrameOutput for KittyOutput<'_> {
    fn present(&mut self, image: RawFrame, projection: Projection) -> Result<()> {
        let now = Instant::now();
        let update = match &mut self.images {
            Images::Dirty(images) => images.present(&mut io::stdout().lock(), image, projection)?,
            Images::Baseline(images) => {
                images.present(&mut self.terminal.terminal, image, projection)?
            }
        };
        self.record(update, now);
        Ok(())
    }
}
fn latest_font(fallback: FontSize) -> FontSize {
    ratatui::crossterm::terminal::window_size()
        .ok()
        .and_then(|s| {
            let width = s.width.checked_div(s.columns)?;
            let height = s.height.checked_div(s.rows)?;
            ((4..=256).contains(&width) && (6..=256).contains(&height))
                .then_some(FontSize::new(width, height))
        })
        .unwrap_or(fallback)
}

/// Err is only pre-play unavailability (safe to fall back to ordinary text).
/// Once a real GUI is visible, any failure ends the session rather
/// than silently starting a second game. So does a request to stop.
pub(crate) fn run() -> std::result::Result<io::Result<()>, String> {
    let stop = StopSignals::new().map_err(|e| e.to_string())?;
    match show(&stop) {
        Err(reason) if stop.requested() => Ok(Err(io::Error::other(reason))),
        result => result,
    }
}
fn show(stop: &StopSignals) -> std::result::Result<io::Result<()>, String> {
    let mut terminal = TerminalGuard::new().map_err(|e| e.to_string())?;
    let graphics = Graphics::detect(false).map_err(str::to_owned)?;
    if graphics.kind != ProtocolType::Kitty || !graphics.compress {
        return Err("this terminal does not show compressed Kitty pictures".into());
    }
    // Explicit diagnostic option, or automatically keep the original
    // full-frame graphics path if the tiny root edit is not supported.
    let forced = std::env::args_os().any(|arg| arg == "--full-gui-baseline");
    let mut fallback = if forced {
        Some("diagnostic baseline requested".to_owned())
    } else {
        match tiles::probe(graphics.id) {
            Ok(true) => None,
            Ok(false) => Some("terminal root edit probe failed".to_owned()),
            Err(error) => Some(format!("terminal root edit probe: {error}")),
        }
    };
    let images = if fallback.is_some() {
        Images::Baseline(BaselineOutput::new(graphics.id))
    } else {
        Images::Dirty(TiledOutput::new(graphics.id, !crate::tui::herdr::inside()))
    };
    let mut font = latest_font(graphics.font);
    let mut initial = images
        .projection(terminal.area().map_err(|e| e.to_string())?, font)
        .ok_or("terminal pane is too small")?;
    // The window takes a second or two.
    let _ = write!(io::stdout(), "\x1b[HStarting Solgame... (Ctrl+C stops)");
    let _ = io::stdout().flush();
    let request_gpu = std::env::args_os().any(|arg| arg == "--full-gui-gpu");
    let mut gpu_fallback = None;
    let mut gui = match PrivateGui::start(initial.pixels, request_gpu, font, stop) {
        Ok(gui) => gui,
        Err(error) if request_gpu && !stop.requested() => {
            // No GUI frame or input has occurred yet. The failed private GPU
            // child/display have already been dropped – software
            // fallback cannot duplicate a previously visible game.
            gpu_fallback = Some(error.to_string());
            PrivateGui::start(initial.pixels, false, font, stop).map_err(|e| e.to_string())?
        }
        Err(error) => return Err(error.to_string()),
    };
    let mut read_time = Duration::ZERO;
    let first = (|| -> Result<RawFrame> {
        loop {
            let reading = Instant::now();
            let frame = gui.first_frame(stop)?;
            read_time = reading.elapsed();
            // Nothing else tells of a terminal resized during the start.
            font = latest_font(font);
            let now = images
                .projection(terminal.area()?, font)
                .ok_or("terminal pane is too small")?;
            if now == initial {
                return Ok(frame);
            }
            initial = now;
            gui.resize(initial.pixels)?;
            thread::sleep(KEY_HOLD);
        }
    })();
    let frame = match first {
        Ok(frame) => frame,
        Err(error) => {
            gui.shutdown();
            return Err(error.to_string());
        }
    };
    let _ = clear_screen(&mut terminal.terminal);
    let renderer = gui.gpu.as_ref().map(|frames| frames.renderer().to_owned());
    let right_clicks = super::super::herdr::RightClicks::start();
    let mut output = KittyOutput {
        terminal: &mut terminal,
        images,
        stats: Stats::default(),
    };
    let started = Instant::now();
    // Before crossterm starts reading input, check real-size root uploads AND
    // placements. Herdr may ACK a huge unforwardable image; our bounded bands
    // are essential in addition to this check. On parser rejection, retain
    // the same GUI/controller but switch to its known full-frame transport.
    let result = (|| -> Result<bool> {
        if matches!(output.images, Images::Dirty(_)) {
            output.stats.read += 1;
            output.stats.read_time += read_time;
            if let Err(error) = output.checked_first(frame, initial) {
                fallback = Some(format!("initial dirty GUI presentation: {error}"));
                output.forget()?;
                output.images =
                    Images::Baseline(BaselineOutput::new(graphics.id.wrapping_add(100).max(1)));
                initial = output
                    .images
                    .projection(output.terminal.area()?, font)
                    .ok_or("terminal pane too small for diagnostic baseline")?;
                gui.resize(initial.pixels)?;
            }
        }
        play(&mut gui, &mut output, initial, font, stop)
    })();
    let restart = matches!(result, Ok(true));
    gui.shutdown();
    let stats = std::mem::take(&mut output.stats);
    drop(output);
    drop(terminal);
    for line in gui.unsaved() {
        // The terminal may be closed, and then `eprintln!` panics.
        let _ = writeln!(io::stderr(), "{line}");
    }
    drop(gui);
    if let Some(Err(reason)) = &right_clicks {
        let _ = writeln!(io::stderr(), "Herdr right-click: {reason}");
    }
    if restart {
        eprintln!("Start Solgame again to use the changes.");
    }
    if std::env::var_os("SOLGAME_FRAME_STATS").is_none() {
        return Ok(result
            .map(drop)
            .map_err(|e| io::Error::other(e.to_string())));
    }
    if let Some(renderer) = renderer {
        eprintln!("Full GUI source: GPU EGL pbuffer, {renderer}");
    } else if let Some(reason) = gpu_fallback {
        eprintln!(
            "Full GUI GPU startup unavailable ({reason}); used private Xvfb software source."
        );
    } else {
        eprintln!("Full GUI source: private Xvfb software source");
    }
    if let Some(reason) = fallback {
        eprintln!(
            "Full GUI used full-frame baseline ({reason}); byte count is compressed payload estimate."
        );
    }
    eprintln!(
        "Full GUI terminal: {:.2?}, {} captures, {} frames sent, {} identical skipped, {}/{} dirty/total tiles, {} graphics wire bytes (headers included), read {:.2?}, encode/send {:.2?}",
        started.elapsed(),
        stats.read,
        stats.sent,
        stats.unchanged,
        stats.dirty_tiles,
        stats.total_tiles,
        stats.wire_bytes,
        stats.read_time,
        stats.present_time
    );
    Ok(result
        .map(drop)
        .map_err(|e| io::Error::other(e.to_string())))
}
/// True when the window asked to be started again.
fn play(
    gui: &mut impl OffscreenSession,
    output: &mut KittyOutput<'_>,
    initial: Projection,
    font: FontSize,
    stop: &StopSignals,
) -> Result<bool> {
    let mut projection = Some(initial);
    let mut watched = tiles::focused();
    gui.focus(watched)?;
    let mut next = Instant::now();
    while !stop.requested() && gui.exit_status()?.is_none() {
        // Keep the entire sequence, including a fast drag's excursion and
        // return. The ordered bounded input queue cancels on overload.
        for _ in 0..64 {
            if !event::poll(Duration::ZERO)? {
                break;
            }
            let input = event::read()?;
            if matches!(input,Event::Key(k) if k.code==KeyCode::Char('c')&&k.modifiers.contains(KeyModifiers::CONTROL))
            {
                return Ok(false);
            }
            if matches!(input, Event::Resize(..)) {
                gui.cancel()?;
                output.forget()?;
                projection = output
                    .images
                    .projection(output.terminal.area()?, latest_font(font));
                gui.focus(watched && projection.is_some())?;
                if let Some(p) = projection {
                    gui.resize(p.pixels)?;
                }
                if projection.is_none() {
                    output.terminal.terminal.draw(|frame| {
                        frame.render_widget(
                            ratatui::widgets::Paragraph::new(
                                "Full GUI: resize the pane, or Ctrl+C to quit.",
                            ),
                            frame.area(),
                        )
                    })?;
                }
                next = Instant::now() + KEY_HOLD;
                continue;
            }
            if matches!(input, Event::FocusLost) {
                watched = false;
                gui.focus(false)?;
                continue;
            }
            if matches!(input, Event::FocusGained) {
                watched = true;
                gui.focus(projection.is_some())?;
                continue;
            }
            if let Some(input) = projection
                .filter(|_| output.images.ready())
                .and_then(|p| VirtualInput::project(input, p))
            {
                gui.event(input)?;
            }
        }
        gui.tick()?;
        if Instant::now() >= next {
            if let Some(p) = projection {
                let now = Instant::now();
                let image = match gui.capture() {
                    Ok(image) => image,
                    Err(error) => {
                        // A normal Ctrl+Q may destroy the drawable just before
                        // the owned child becomes waitable. Give it a bounded
                        // chance to exit, then still check its exit status.
                        let deadline = Instant::now() + Duration::from_millis(300);
                        while gui.exit_status()?.is_none() && Instant::now() < deadline {
                            thread::sleep(Duration::from_millis(10));
                        }
                        if gui.exit_status()?.is_some() {
                            break;
                        }
                        return Err(error);
                    }
                };
                let Some(image) = image else {
                    thread::sleep(Duration::from_millis(3));
                    continue;
                };
                next = now + output.images.period();
                output.stats.read += 1;
                output.stats.read_time += now.elapsed();
                output.present(image, p)?;
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    if let Some(status) = gui.exit_status()? {
        if status.code() == Some(solgame_app::platform::PRIVATE_GUI_RESTART) {
            return Ok(true);
        }
        if !status.success() {
            return Err(format!("private GUI exited with {status}").into());
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_cursor_is_shown_after_leaving_the_alternate_screen() {
        let mut wire = Vec::new();
        restore_shell_screen(&mut wire).unwrap();
        assert_eq!(wire, b"\x1b[?1049l\x1b[?25h");
    }
    #[test]
    fn authenticated_cookie_is_private_and_wildcard_has_correct_fields() {
        let cookie = [0x42; 16];
        let data = authority(&cookie);
        assert_eq!(&data[..8], &[255, 255, 0, 0, 0, 0, 0, 18]);
        assert_eq!(&data[8..26], AUTH_NAME);
        assert_eq!(&data[26..28], &16u16.to_be_bytes());
        assert_eq!(&data[28..], &cookie);
    }
    #[test]
    fn projection_fills_pane_and_resizes_the_actual_gui_with_a_bounded_canvas() {
        let font = FontSize::new(10, 20);
        let area = Rect::new(0, 0, 230, 64);
        let p = Projection::initial(area, font).unwrap();
        assert_eq!(p.cells, area);
        assert_eq!(p.pixels, (2300, 1280));
        assert_eq!(p.point(0, 0), Some((5, 10)));
        let smaller = Rect::new(2, 3, 70, 25);
        let q = Projection::initial(smaller, font).unwrap();
        assert_eq!(q.cells, smaller);
        assert_eq!(q.pixels, (700, 500));
        assert!(q.point(0, 0).is_none());
        assert_eq!(
            q.point(q.cells.right() - 1, q.cells.bottom() - 1),
            Some((695, 490))
        );
        let huge = Rect::new(0, 0, 460, 160);
        let r = Projection::initial(huge, font).unwrap();
        assert_eq!(r.cells, huge);
        assert!(r.pixels.0 <= MAX_W && r.pixels.1 <= MAX_H);
        assert!(r.point(r.cells.right() - 1, r.cells.bottom() - 1).is_some());
        assert!(Projection::initial(Rect::new(0, 0, 20, 10), font).is_none());
    }
    #[test]
    fn keyboard_map_retains_required_shift_and_control() {
        let keys = KeyMap {
            first: 8,
            columns: 2,
            symbols: vec![0xffe1, 0, 0xffe3, 0, b'q' as u32, b'Q' as u32],
        };
        assert_eq!(
            keys.keys(KeyStroke {
                code: KeyCode::Char('q'),
                modifiers: KeyModifiers::CONTROL
            }),
            Some(vec![9, 10])
        );
        assert_eq!(
            keys.keys(KeyStroke {
                code: KeyCode::Char('Q'),
                modifiers: KeyModifiers::NONE
            }),
            Some(vec![8, 10])
        );
        assert!(keys
            .keys(KeyStroke {
                code: KeyCode::Char('å'),
                modifiers: KeyModifiers::NONE
            })
            .is_none());
    }
}
