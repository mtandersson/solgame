//! Which way to play the program starts in, from its arguments and surroundings.
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub const HELP: &str = "\
Usage: solgame [options]

Without options Solgame opens its window, or plays in the terminal when there
is no graphical environment.

  --tui             play in the terminal, with card pictures if it can show them
  --tui-simple      play in the terminal with text only
  --tui-full-gui    show the whole window in the terminal (Linux, experimental)
  --server          serve the browser version on this computer
  --web             the same, and open it in the default browser
  --port NUMBER     the port of --server and --web (8000)
  --host ADDRESS    the address they listen on (127.0.0.1, only this computer)
  --seed NUMBER     start with this deal
  --reduced-motion  no animations in the window
  --help            show this text";

/// What the terminal should draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terminal {
    /// Card pictures where the terminal shows them, otherwise text.
    Best,
    Simple,
    /// Card pictures, and the reason if there are none. iTerm2 cannot tell that
    /// it shows pictures, so they can be asked for.
    Pictures {
        iterm2: bool,
    },
    /// The whole window, and the reason if it cannot be shown.
    FullGui,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Window,
    Terminal(Terminal),
    Web { at: SocketAddr, open: bool },
    Help,
}

/// The ways to play in this build.
#[derive(Clone, Copy)]
pub struct Build {
    pub window: bool,
    pub terminal: bool,
    pub web: bool,
}

impl Build {
    pub const THIS: Self = Self {
        window: cfg!(feature = "window"),
        terminal: cfg!(feature = "tui"),
        web: cfg!(feature = "web"),
    };
}

pub fn mode(
    args: impl IntoIterator<Item = String>,
    build: Build,
    graphical: impl FnOnce() -> bool,
) -> Result<Mode, String> {
    let mut terminal = None;
    let (mut serve, mut open) = (false, false);
    let (mut port, mut host) = (None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (name, mut value) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (arg.as_str(), None),
        };
        match name {
            "--help" | "-h" => return Ok(Mode::Help),
            "--tui-simple" => terminal = Some(Terminal::Simple),
            "--tui-full-gui" => terminal = Some(Terminal::FullGui),
            "--tui-graphics" => {
                let iterm2 = value.as_deref() == Some("iterm2");
                terminal = Some(Terminal::Pictures { iterm2 });
            }
            "--tui" | "--herdr-right-click" => {
                terminal.get_or_insert(Terminal::Best);
            }
            "--server" => serve = true,
            "--web" => (serve, open) = (true, true),
            "--port" | "--host" => {
                let given = value.take().or_else(|| args.next()).unwrap_or_default();
                let wrong = || format!("{name} cannot be \"{given}\".");
                if name == "--port" {
                    port = Some(given.parse::<u16>().map_err(|_| wrong())?);
                } else {
                    host = Some(given.parse::<IpAddr>().map_err(|_| wrong())?);
                }
            }
            _ => {}
        }
    }
    if serve && terminal.is_some() {
        return Err("Choose either the terminal or the browser version.".into());
    }
    let web = |open| Mode::Web {
        at: SocketAddr::new(
            host.unwrap_or(Ipv4Addr::LOCALHOST.into()),
            port.unwrap_or(8000),
        ),
        open,
    };
    if serve {
        return if build.web {
            Ok(web(open))
        } else {
            Err("This build has no browser version. Build with the feature web.".into())
        };
    }
    let only_web = !build.window && !build.terminal;
    if (port.is_some() || host.is_some()) && !only_web {
        return Err("--port and --host need --server or --web.".into());
    }
    match terminal {
        Some(terminal) if build.terminal => Ok(Mode::Terminal(terminal)),
        Some(_) => Err("This build has no terminal version. Build with the feature tui.".into()),
        None if only_web => Ok(web(false)),
        None if build.window && (!build.terminal || graphical()) => Ok(Mode::Window),
        None => Ok(Mode::Terminal(Terminal::Best)),
    }
}

/// Whether a window can open here. A variable left from another session does not
/// count, so this asks the display itself.
#[cfg(all(feature = "window", target_os = "linux"))]
pub fn graphical() -> bool {
    if solgame_app::platform::offscreen_child() {
        return true;
    }
    let set = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    let wayland = || {
        let name = std::path::PathBuf::from(set("WAYLAND_DISPLAY")?);
        let socket = match set("XDG_RUNTIME_DIR") {
            Some(folder) => std::path::Path::new(&folder).join(name),
            None => name,
        };
        std::os::unix::net::UnixStream::connect(socket).ok()
    };
    set("DISPLAY").is_some_and(|_| x11rb::connect(None).is_ok()) || wayland().is_some()
}

/// macOS and Windows always have a desktop, but not for who logs in from afar.
#[cfg(all(feature = "window", not(target_os = "linux")))]
pub fn graphical() -> bool {
    std::env::var_os("SSH_CONNECTION").is_none()
}

#[cfg(not(feature = "window"))]
pub fn graphical() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Build = Build {
        window: true,
        terminal: true,
        web: true,
    };

    fn start(args: &str, build: Build, graphical: bool) -> Result<Mode, String> {
        mode(args.split_whitespace().map(String::from), build, || {
            graphical
        })
    }

    #[test]
    fn the_surroundings_decide_unless_the_player_does() {
        let best = Ok(Mode::Terminal(Terminal::Best));
        assert_eq!(start("--seed 4", ALL, true), Ok(Mode::Window));
        assert_eq!(start("--seed 4", ALL, false), best);
        assert_eq!(start("--tui", ALL, true), best);
        assert_eq!(
            start("--tui-full-gui --herdr-right-click", ALL, true),
            Ok(Mode::Terminal(Terminal::FullGui))
        );
        for args in ["--tui-simple", "--tui --tui-simple", "--tui-simple --tui"] {
            assert_eq!(
                start(args, ALL, true),
                Ok(Mode::Terminal(Terminal::Simple)),
                "{args}"
            );
        }
    }

    #[test]
    fn a_smaller_build_starts_what_it_has() {
        let none = Build {
            window: false,
            terminal: false,
            web: false,
        };
        let window = Build {
            window: true,
            ..none
        };
        let web = Build { web: true, ..none };
        assert_eq!(start("", window, false), Ok(Mode::Window));
        assert!(start("--tui", window, true).is_err());
        assert!(start("--server", window, true).is_err());
        let at = "127.0.0.1:9000".parse().unwrap();
        assert_eq!(
            start("--port 9000", web, true),
            Ok(Mode::Web { at, open: false })
        );
    }

    #[test]
    fn the_browser_version_takes_an_address() {
        let web = |at: &str, open| {
            Ok(Mode::Web {
                at: at.parse().unwrap(),
                open,
            })
        };
        assert_eq!(start("--server", ALL, false), web("127.0.0.1:8000", false));
        assert_eq!(
            start("--web --port=81 --host 0.0.0.0", ALL, true),
            web("0.0.0.0:81", true)
        );
        for wrong in [
            "--server --port",
            "--web --port 70000",
            "--port 81",
            "--web --tui",
        ] {
            assert!(start(wrong, ALL, true).is_err(), "{wrong}");
        }
    }
}
