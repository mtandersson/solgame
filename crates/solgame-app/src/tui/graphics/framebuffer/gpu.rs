//! Direct hardware-pbuffer frame source. The private X11 server is retained
//! for native GUI input/focus/resize only. Pixel transfer uses a private
//! request/reply Unix stream with at most one complete frame in flight.
use super::contract::FrameHeader;
use super::{OwnedProcess, PixelLayout, RawFrame, Result};
use std::{
    cell::Cell,
    io::{self, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(2);
/// Keys and the mouse wait while a frame is waited for.
const FRAME_WAIT: Duration = Duration::from_millis(50);

fn authenticate(socket: &UnixStream, expected_pid: u32) -> Result<()> {
    let peer = rustix::net::sockopt::get_socket_peercred(socket)?;
    if peer.pid.as_raw_nonzero().get() as u32 != expected_pid {
        return Err("private GPU socket peer is not the owned child".into());
    }
    Ok(())
}

// The timeout covers the whole message, not each individual partial read.
fn read_until(socket: &UnixStream, mut buffer: &mut [u8], deadline: Instant) -> io::Result<()> {
    while !buffer.is_empty() {
        let remain = deadline.saturating_duration_since(Instant::now());
        if remain.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "private GPU frame timeout",
            ));
        }
        socket.set_read_timeout(Some(remain))?;
        let mut reader = socket;
        match reader.read(buffer) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "private GPU disconnected",
                ));
            }
            Ok(n) => buffer = &mut buffer[n..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
pub(super) struct GpuListener(UnixListener);
impl GpuListener {
    pub fn bind(path: &Path) -> io::Result<Self> {
        let listener = UnixListener::bind(path)?;
        listener.set_nonblocking(true)?;
        Ok(Self(listener))
    }
    pub fn accept(self, child: &mut OwnedProcess) -> Result<GpuFrames> {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            match self.0.accept() {
                Ok((socket, _)) => {
                    authenticate(&socket, child.0.id())?;
                    return GpuFrames::handshake(socket);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if child.finished()? || Instant::now() >= deadline {
                        return Err("private GPU frame producer did not connect".into());
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
}

pub(super) struct GpuFrames {
    stream: UnixStream,
    /// A frame has been asked for and has not arrived.
    asked: Cell<bool>,
    renderer: String,
}
fn hardware_renderer(renderer: &str) -> bool {
    let name = renderer.to_ascii_lowercase();
    // Reject known CPU renderers. Actual hardware identity is provided by
    // GL_RENDERER from the private current context, never a heuristic based
    // on whether hardware happens to be present in the machine.
    !name.trim().is_empty()
        && ![
            "llvmpipe",
            "softpipe",
            "swrast",
            "swiftshader",
            "lavapipe",
            "software rasterizer",
        ]
        .iter()
        .any(|tag| name.contains(tag))
}
impl GpuFrames {
    fn handshake(stream: UnixStream) -> Result<Self> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        let deadline = Instant::now() + TIMEOUT;
        let mut header = [0; 7];
        read_until(&stream, &mut header, deadline)?;
        if &header[..5] != b"MQFP1" {
            return Err("private GPU frame protocol mismatch".into());
        }
        let length = usize::from(u16::from_le_bytes([header[5], header[6]]));
        if length == 0 || length > 1024 {
            return Err("invalid private GPU renderer length".into());
        }
        let mut bytes = vec![0; length];
        read_until(&stream, &mut bytes, deadline)?;
        let renderer = String::from_utf8(bytes)?;
        if !hardware_renderer(&renderer) {
            return Err(format!("offscreen EGL selected a CPU renderer: {renderer}").into());
        }
        Ok(Self {
            stream,
            asked: Cell::new(false),
            renderer,
        })
    }
    pub fn renderer(&self) -> &str {
        &self.renderer
    }
    /// None while the window is busy. A slow frame must not end the game.
    pub fn capture(&self, expected: (u16, u16)) -> Result<Option<RawFrame>> {
        // A resize event may reach the renderer while a request is in
        // flight. Discard the bounded stale frame rather than displaying it
        // under a new input projection. The parent never queues requests.
        for _ in 0..3 {
            let mut socket = &self.stream;
            if !self.asked.replace(true) {
                socket.write_all(b"F")?;
            }
            let mut header = [0; 16];
            socket.set_read_timeout(Some(FRAME_WAIT))?;
            match socket.read(&mut header[..1]) {
                Ok(0) => return Err("private GPU disconnected".into()),
                Ok(_) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    return Ok(None);
                }
                Err(error) => return Err(error.into()),
            }
            // A frame is written by its own thread, so the rest follows at once.
            let deadline = Instant::now() + TIMEOUT;
            read_until(socket, &mut header[1..], deadline)?;
            let header = FrameHeader::decode(header)?;
            let mut rgba = vec![0; header.length];
            read_until(socket, &mut rgba, deadline)?;
            self.asked.set(false);
            if header.size == expected {
                return RawFrame::new(header.size, PixelLayout::RgbaBottomUp, rgba).map(Some);
            }
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn socket_requires_the_owned_peer_process() {
        let (socket, _peer) = UnixStream::pair().unwrap();
        assert!(authenticate(&socket, std::process::id()).is_ok());
        assert!(authenticate(&socket, std::process::id().wrapping_add(1)).is_err());
    }
    #[test]
    fn rejects_known_cpu_renderers() {
        for name in [
            "llvmpipe (LLVM)",
            "SwiftShader Device",
            "zink (llvmpipe)",
            "",
        ] {
            assert!(!hardware_renderer(name));
        }
        assert!(hardware_renderer("AMD Ryzen 7 (radeonsi, ACO)"));
    }
    #[test]
    fn frame_request_has_bounded_header_and_drops_stale_resize_frame() {
        let (client, mut child) = UnixStream::pair().unwrap();
        let writer = thread::spawn(move || {
            child.write_all(b"MQFP1").unwrap();
            let renderer = b"AMD (radeonsi)";
            child
                .write_all(&(renderer.len() as u16).to_le_bytes())
                .unwrap();
            child.write_all(renderer).unwrap();
            for w in [1u32, 2] {
                // Longer than one wait: asking again must not ask twice.
                thread::sleep(FRAME_WAIT * 2);
                let mut request = [0];
                child.read_exact(&mut request).unwrap();
                assert_eq!(request, [b'F']);
                child.write_all(b"RGBA").unwrap();
                child.write_all(&w.to_le_bytes()).unwrap();
                child.write_all(&1u32.to_le_bytes()).unwrap();
                child.write_all(&(w * 4).to_le_bytes()).unwrap();
                child.write_all(&[1, 2, 3, 255].repeat(w as usize)).unwrap();
            }
        });
        let gpu = GpuFrames::handshake(client).unwrap();
        let frame = loop {
            if let Some(frame) = gpu.capture((2, 1)).unwrap() {
                break frame;
            }
        };
        assert_eq!(
            frame.rgba(ratatui::layout::Rect::new(0, 0, 2, 1)).as_raw(),
            &[1, 2, 3, 255, 1, 2, 3, 255]
        );
        writer.join().unwrap();
    }
}
