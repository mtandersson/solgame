//! Serves the browser version from this program: `solgame --server`.
//!
//! A release build carries the page inside, see `build.rs`. A development build
//! makes it with `scripts/build-web.sh` when it is asked for.
use std::{
    borrow::Cow,
    io::{self, BufRead as _, BufReader, Read as _, Write},
    net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    time::Duration,
};

struct Page {
    path: Cow<'static, str>,
    body: Cow<'static, [u8]>,
    gzip: bool,
}

/// The files inside this program, compressed.
const BUILT_IN: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/site.rs"));

fn site() -> io::Result<Vec<Page>> {
    #[cfg(debug_assertions)]
    if BUILT_IN.is_empty() {
        return build_site();
    }
    if BUILT_IN.is_empty() {
        return Err(io::Error::other(
            "This build has no browser version. Run \"rustup target add \
             wasm32-unknown-unknown\" and build Solgame again.",
        ));
    }
    let page = |&(path, body)| Page {
        path: Cow::Borrowed(path),
        body: Cow::Borrowed(body),
        gzip: true,
    };
    Ok(BUILT_IN.iter().map(page).collect())
}

#[cfg(debug_assertions)]
fn build_site() -> io::Result<Vec<Page>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    eprintln!("Building the browser version...");
    let status = std::process::Command::new("bash")
        .arg(root.join("scripts/build-web.sh"))
        // Windows then looks in PATH before its own folder, where bash is WSL.
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Could not build the browser version."));
    }
    let site = root.join("target/web");
    let mut pages = Vec::new();
    let mut folders = vec![site.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let file = entry?.path();
            if file.is_dir() {
                folders.push(file);
                continue;
            }
            let path = file.strip_prefix(&site).unwrap_or(&file);
            pages.push(Page {
                path: path.to_string_lossy().replace('\\', "/").into(),
                body: std::fs::read(&file)?.into(),
                gzip: false,
            });
        }
    }
    Ok(pages)
}

pub fn run(at: SocketAddr, open: bool) -> io::Result<()> {
    let site = Arc::new(site()?);
    let listener = TcpListener::bind(at).map_err(|error| {
        io::Error::other(format!(
            "Could not use {at}: {error}. Choose another port with --port. \
             The browser keeps saved games for each port."
        ))
    })?;
    let address = address(listener.local_addr()?);
    println!("Solgame is at {address} (Ctrl+C stops)");
    if open {
        let page = address.clone();
        let _ = std::thread::Builder::new().spawn(move || {
            if !solgame_app::platform::open_page(&page) {
                eprintln!("Could not open the browser. Open {page} yourself.");
            }
        });
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            // Such as too many open files; do not spin on it.
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let site = Arc::clone(&site);
        // A browser that goes away early is not worth a message.
        let thread = std::thread::Builder::new();
        // Without room for a thread the browser has to ask again.
        let _ = thread.spawn(move || drop(answer(stream, &site)));
    }
    Ok(())
}

/// Browsers only keep games and use the clipboard on HTTPS and `localhost`.
fn address(at: SocketAddr) -> String {
    let ip = at.ip();
    // The other loopback addresses are not `localhost`.
    if ip == Ipv4Addr::LOCALHOST || ip == Ipv6Addr::LOCALHOST || ip.is_unspecified() {
        format!("http://localhost:{}/", at.port())
    } else {
        format!("http://{at}/")
    }
}

fn answer(mut stream: TcpStream, site: &[Page]) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(60)))?;
    let mut request = BufReader::new((&stream).take(16 * 1024));
    let mut first = String::new();
    request.read_line(&mut first)?;
    // Read it all, or closing may reset the connection before the answer is read.
    let mut line = String::new();
    while request.read_line(&mut line)? > 2 {
        line.clear();
    }
    respond(&first, site, &mut stream)
}

fn respond(request: &str, site: &[Page], out: &mut impl Write) -> io::Result<()> {
    let mut words = request.split_whitespace();
    let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    if method != "GET" && method != "HEAD" {
        return write!(
            out,
            "HTTP/1.1 405 Method Not Allowed\r\nAllow: GET, HEAD\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
    }
    let path = target.split(['?', '#']).next().unwrap_or("");
    let path = path.strip_prefix('/').unwrap_or(path);
    let find = |path: &str| site.iter().find(|page| page.path == path);
    let page = if path.is_empty() || path.ends_with('/') {
        find(&format!("{path}index.html"))
    } else {
        find(path)
    };
    let Some(page) = page else {
        // Links inside a folder's page need the slash.
        if find(&format!("{path}/index.html")).is_some() {
            return write!(
                out,
                "HTTP/1.1 301 Moved Permanently\r\nLocation: /{path}/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        }
        return write!(
            out,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
    };
    write!(
        out,
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}Cache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        kind(&page.path),
        page.body.len(),
        if page.gzip { "Content-Encoding: gzip\r\n" } else { "" },
    )?;
    if method == "GET" {
        out.write_all(&page.body)?;
    }
    out.flush()
}

fn kind(path: &str) -> &'static str {
    match path.rsplit_once('.').map_or("", |(_, ending)| ending) {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(request: &str) -> String {
        let page = |path: &'static str, body: &'static [u8], gzip| Page {
            path: path.into(),
            body: body.into(),
            gzip,
        };
        let site = [
            page("index.html", b"front", false),
            page("solgame.wasm", b"game", true),
            page("licenses/index.html", b"terms", false),
        ];
        let mut out = Vec::new();
        respond(request, &site, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_browser_finds_the_game_and_its_licences() {
        assert!(get("GET /?x=1 HTTP/1.1").ends_with("\r\n\r\nfront"));
        assert!(get("GET /licenses/ HTTP/1.1").ends_with("\r\n\r\nterms"));
        assert!(get("GET /licenses HTTP/1.1").contains("Location: /licenses/\r\n"));
        let game = get("GET /solgame.wasm HTTP/1.1");
        // Browsers only compile while loading if the type is right.
        assert!(game.contains("Content-Type: application/wasm\r\n"));
        assert!(game.contains("Content-Encoding: gzip\r\n"));
        assert!(get("HEAD / HTTP/1.1").ends_with("Connection: close\r\n\r\n"));
    }

    #[test]
    fn the_address_shown_is_where_the_game_is() {
        let shown = |at: &str| address(at.parse().unwrap());
        assert_eq!(shown("127.0.0.1:8000"), "http://localhost:8000/");
        assert_eq!(shown("0.0.0.0:81"), "http://localhost:81/");
        assert_eq!(shown("127.0.0.2:81"), "http://127.0.0.2:81/");
    }

    #[test]
    fn nothing_else_is_served() {
        for path in ["/../Cargo.toml", "/other", "//etc/passwd"] {
            assert!(get(&format!("GET {path} HTTP/1.1")).starts_with("HTTP/1.1 404"));
        }
        assert!(get("POST / HTTP/1.1").starts_with("HTTP/1.1 405"));
        assert!(get("").starts_with("HTTP/1.1 405"));
    }
}
