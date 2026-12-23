//! Put text on the clipboard, and say it is there only after reading it back.
use super::Copied;
use crate::appearance::{atomic_save, user_config};
use solgame_app::platform;
use std::path::{Path, PathBuf};

/// Copy `text` and return what to tell the player. When reading the
/// text back fails it is saved to a file instead.
pub fn copy(what: Copied, text: &str) -> String {
    let error = match set(text) {
        Ok(()) => return what.message(Some(true)).to_owned(),
        Err(error) => error,
    };
    eprintln!("Clipboard: {error}");
    let name = match what {
        Copied::Deal => "Deal",
        Copied::GameState => "Game state",
        Copied::Rules => "Rules",
    };
    fallback(name, text, user_config("copied.txt"))
}

fn fallback(what: &str, text: &str, path: Option<PathBuf>) -> String {
    let saved = path.ok_or_else(|| std::io::Error::other("No user directory"));
    let saved = saved.and_then(|path| {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        atomic_save(&path, text.as_bytes())?;
        Ok(path)
    });
    match saved {
        Ok(path) => format!(
            "Could not confirm the copy. {what} saved in {}",
            short(&path)
        ),
        Err(error) => {
            eprintln!("Clipboard file: {error}");
            format!("Could not confirm the copy. {what} could not be saved to a file either.")
        }
    }
}

/// The path with the home directory as `~`, to fit the message line.
fn short(path: &Path) -> String {
    let home = std::env::var_os("HOME").filter(|home| !home.is_empty());
    match home.and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

#[cfg(not(target_os = "linux"))]
fn set(text: &str) -> Result<(), String> {
    use macroquad::miniquad::window::clipboard_get;
    // Another program, such as a clipboard manager, may hold it for a moment.
    for _ in 0..10 {
        platform::copy(text);
        if clipboard_get().as_deref() == Some(text) {
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            super::keep::remember(text);
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Err("the text could not be read back".into())
}

/// Miniquad's X11 clipboard refuses `TARGETS`, the request that lists the
/// available formats. GNOME asks for it before it offers the text to Wayland
/// programs, so nothing could be pasted there (#831). Serve the text ourselves.
/// Without an X server the game uses Miniquad's Wayland clipboard. Some programs
/// can paste from it, but it cannot be checked from here.
#[cfg(target_os = "linux")]
fn set(text: &str) -> Result<(), String> {
    x11::set(text).map_err(|error| {
        platform::copy(text);
        error.to_string()
    })
}

#[cfg(target_os = "linux")]
mod x11 {
    use std::error::Error;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::Mutex;
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};
    use x11rb::connection::Connection;
    use x11rb::protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _};
    use x11rb::protocol::{xproto::*, Event};
    use x11rb::rust_connection::RustConnection;
    use x11rb::wrapper::ConnectionExt as _;

    type Result<T> = std::result::Result<T, Box<dyn Error>>;

    /// How long each wait for a copy may hold up the game.
    const PATIENCE: Duration = Duration::from_millis(500);

    x11rb::atom_manager! {
        Atoms: AtomsCookie {
            CLIPBOARD,
            TARGETS,
            TIMESTAMP,
            UTF8_STRING,
            TEXT_UTF8: b"text/plain;charset=utf-8",
            TEXT: b"text/plain",
            SOLGAME_CLIPBOARD,
        }
    }

    impl Atoms {
        fn formats(&self) -> [Atom; 3] {
            [self.UTF8_STRING, self.TEXT_UTF8, self.TEXT]
        }
    }

    struct Copy {
        text: String,
        claimed: Sender<std::result::Result<(), String>>,
    }

    struct Owner {
        window: Window,
        copies: Sender<Copy>,
        thread: JoinHandle<()>,
    }

    /// One window owns the clipboard for as long as the game runs, so that a
    /// change of owner within this process can only be Macroquad's doing; see
    /// `serve`. It is replaced only when its thread has ended.
    static OWNER: Mutex<Option<Owner>> = Mutex::new(None);

    fn start_owner() -> Result<Owner> {
        let client = Client::new()?;
        let window = client.window;
        let (copies, received) = channel();
        let thread = std::thread::Builder::new()
            .name("clipboard".into())
            .spawn(move || {
                if let Err(error) = client.serve(&received) {
                    eprintln!("Clipboard: {error}");
                }
            })?;
        Ok(Owner {
            window,
            copies,
            thread,
        })
    }

    /// A connection with a hidden window of its own, apart from the game's.
    struct Client {
        conn: RustConnection,
        window: Window,
        atoms: Atoms,
    }

    impl Client {
        fn new() -> Result<Self> {
            let (conn, index) = x11rb::connect(None)?;
            let root = conn.setup().roots[index].root;
            let window = conn.generate_id()?;
            let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
            conn.create_window(
                0,
                window,
                root,
                0,
                0,
                1,
                1,
                0,
                WindowClass::INPUT_ONLY,
                x11rb::COPY_FROM_PARENT,
                &events,
            )?
            .check()?;
            let atoms = Atoms::new(&conn)?.reply()?;
            Ok(Self {
                conn,
                window,
                atoms,
            })
        }

        fn wait<T>(&self, until: Instant, mut pick: impl FnMut(Event) -> Option<T>) -> Result<T> {
            self.conn.flush()?;
            loop {
                while let Some(event) = self.conn.poll_for_event()? {
                    if let Some(found) = pick(event) {
                        return Ok(found);
                    }
                }
                if Instant::now() >= until {
                    return Err("the X server did not answer in time".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }

        /// Own the clipboard from server time `since`.
        fn claim(&self, since: Timestamp) -> Result<()> {
            let clipboard = self.atoms.CLIPBOARD;
            self.conn
                .set_selection_owner(self.window, clipboard, since)?
                .check()?;
            if self.conn.get_selection_owner(clipboard)?.reply()?.owner != self.window {
                return Err("another program kept the clipboard".into());
            }
            Ok(())
        }

        /// An empty write to the owner's window changes nothing, but the server
        /// tells the owner its time, by which it orders changes of the clipboard.
        fn poke(&self, owner: Window) -> Result<()> {
            let (property, string) = (self.atoms.SOLGAME_CLIPBOARD, AtomEnum::STRING);
            self.conn
                .change_property8(PropMode::APPEND, owner, property, string, b"")?
                .check()?;
            Ok(())
        }

        /// The process behind a window, as the X server sees it.
        fn pid(&self, client: Window) -> Result<Option<u32>> {
            let mask = ClientIdMask::LOCAL_CLIENT_PID;
            let ids = self
                .conn
                .res_query_client_ids(&[ClientIdSpec { client, mask }])?
                .reply()?
                .ids;
            Ok(ids.iter().find_map(|id| id.value.first().copied()))
        }

        fn lost_to_ourselves(&self) -> Result<bool> {
            let clipboard = self.atoms.CLIPBOARD;
            let owner = self.conn.get_selection_owner(clipboard)?.reply()?.owner;
            if owner == x11rb::NONE || owner == self.window {
                return Ok(false);
            }
            let ours = self.pid(self.window)?;
            if ours.is_none() || self.pid(owner)? != ours {
                return Ok(false);
            }
            // Programs forwarded over one SSH connection share a process id.
            let (name, string) = (AtomEnum::WM_CLASS, AtomEnum::STRING);
            let class = self
                .conn
                .get_property(false, owner, name, string, 0, 64)?
                .reply()?
                .value;
            Ok(class
                .split(|&byte| byte == 0)
                .any(|name| name == crate::APP_ID.as_bytes()))
        }

        /// Copy each text that arrives and answer paste requests for the latest.
        fn serve(&self, copies: &Receiver<Copy>) -> Result<()> {
            let (mut text, mut since) = (String::new(), x11rb::CURRENT_TIME);
            loop {
                self.conn.flush()?;
                match self.conn.wait_for_event()? {
                    // `copy` pokes the window after sending a text.
                    Event::PropertyNotify(event) => {
                        let mut copied = false;
                        for copy in copies.try_iter() {
                            (text, since) = (copy.text, event.time);
                            let claimed = self.claim(since).map_err(|error| error.to_string());
                            let _ = copy.claimed.send(claimed);
                            copied = true;
                        }
                        if !copied && self.lost_to_ourselves().unwrap_or(false) {
                            // The server refuses if someone has claimed it since.
                            // Look again, in case that was Macroquad once more.
                            since = event.time;
                            if self.claim(since).is_err() {
                                self.poke(self.window)?;
                            }
                        }
                    }
                    // Macroquad's unused widgets put an empty text on the clipboard
                    // in every frame with Ctrl+C or Ctrl+X down. Take it back from
                    // our own process, but never from another program.
                    Event::SelectionClear(_) => self.poke(self.window)?,
                    // The program asking may be gone already. That is its problem.
                    Event::SelectionRequest(request) => {
                        let _ = self.answer(&request, &text, since);
                    }
                    _ => {}
                }
            }
        }

        fn answer(&self, ask: &SelectionRequestEvent, text: &str, since: Timestamp) -> Result<()> {
            // Old clients leave the property out and expect the target's name.
            let property = match ask.property {
                x11rb::NONE => ask.target,
                property => property,
            };
            let (window, target, replace) = (ask.requestor, ask.target, PropMode::REPLACE);
            let written = if target == self.atoms.TARGETS {
                let mut all = vec![self.atoms.TARGETS, self.atoms.TIMESTAMP];
                all.extend(self.atoms.formats());
                self.conn
                    .change_property32(replace, window, property, AtomEnum::ATOM, &all)?
                    .check()
                    .is_ok()
            } else if target == self.atoms.TIMESTAMP {
                self.conn
                    .change_property32(replace, window, property, AtomEnum::INTEGER, &[since])?
                    .check()
                    .is_ok()
            } else if self.atoms.formats().contains(&target) {
                self.conn
                    .change_property8(replace, window, property, target, text.as_bytes())?
                    .check()
                    .is_ok()
            } else {
                false
            };
            let reply = SelectionNotifyEvent {
                response_type: SELECTION_NOTIFY_EVENT,
                sequence: 0,
                time: ask.time,
                requestor: window,
                selection: ask.selection,
                target,
                property: if written { property } else { x11rb::NONE },
            };
            self.conn
                .send_event(false, window, EventMask::NO_EVENT, reply)?
                .check()?;
            Ok(())
        }

        /// Ask the clipboard owner for one format, the way a paste does.
        fn read(&self, target: Atom, until: Instant) -> Result<GetPropertyReply> {
            let (clipboard, property) = (self.atoms.CLIPBOARD, self.atoms.SOLGAME_CLIPBOARD);
            self.conn.convert_selection(
                self.window,
                clipboard,
                target,
                property,
                x11rb::CURRENT_TIME,
            )?;
            let answer = self.wait(until, |event| match event {
                Event::SelectionNotify(event) if event.target == target => Some(event.property),
                _ => None,
            })?;
            if answer == x11rb::NONE {
                return Err("the clipboard refused a format".into());
            }
            let any = AtomEnum::ANY;
            Ok(self
                .conn
                .get_property(true, self.window, property, any, 0, u32::MAX / 4)?
                .reply()?)
        }
    }

    pub fn set(text: &str) -> Result<()> {
        let mut owner = OWNER
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let running = owner.take().filter(|owner| !owner.thread.is_finished());
        let owner = owner.insert(match running {
            Some(running) => running,
            None => start_owner()?,
        });
        let (claimed, result) = channel();
        owner.copies.send(Copy {
            text: text.to_owned(),
            claimed,
        })?;
        // Sent first: if this fails, the owner still has the new text when the
        // fallback makes it take the clipboard back.
        let reader = Client::new()?;
        reader.poke(owner.window)?;
        result.recv_timeout(PATIENCE)??;
        let until = Instant::now() + PATIENCE;
        let targets = reader.read(reader.atoms.TARGETS, until)?;
        let offered = targets
            .value32()
            .is_some_and(|mut all| all.any(|atom| atom == reader.atoms.UTF8_STRING));
        if !offered || reader.read(reader.atoms.UTF8_STRING, until)?.value != text.as_bytes() {
            return Err("the text could not be read back".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_that_cannot_be_copied_is_saved_and_the_message_says_where() {
        let dir = std::env::temp_dir().join(format!("solgame-copy-{}", std::process::id()));
        let path = dir.join("new/copied.txt");
        for text in ["first", "A♠ second"] {
            let message = fallback("Deal", text, Some(path.clone()));
            assert!(message.starts_with("Could not confirm the copy. Deal saved in "));
            assert!(message.ends_with("copied.txt"), "{message}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        }
        // A directory in the way: nothing is saved, and nothing says it was.
        let message = fallback("Deal", "third", Some(dir.join("new")));
        assert!(message.ends_with("either."), "{message}");
        assert!(fallback("Deal", "fourth", None).ends_with("either."));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
