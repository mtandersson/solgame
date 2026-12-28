//! Direct hardware-pbuffer frame source. The private X11 server is retained
//! for native GUI input/focus/resize only. Pixel transfer uses a private
//! request/reply Unix stream with at most one complete frame in flight.
use super::{MAX_H, MAX_W, OwnedProcess, RawFrame, Result};
use std::{
    io::{self, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    thread,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(2);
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
                Ok((socket, _)) => return GpuFrames::handshake(socket),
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
    fn handshake(mut stream: UnixStream) -> Result<Self> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        let mut header = [0; 7];
        stream.read_exact(&mut header)?;
        if &header[..5] != b"MQFP1" {
            return Err("private GPU frame protocol mismatch".into());
        }
        let length = usize::from(u16::from_le_bytes([header[5], header[6]]));
        if length == 0 || length > 1024 {
            return Err("invalid private GPU renderer length".into());
        }
        let mut bytes = vec![0; length];
        stream.read_exact(&mut bytes)?;
        let renderer = String::from_utf8(bytes)?;
        if !hardware_renderer(&renderer) {
            return Err(format!("offscreen EGL selected a CPU renderer: {renderer}").into());
        }
        Ok(Self { stream, renderer })
    }
    pub fn renderer(&self) -> &str {
        &self.renderer
    }
    pub fn capture(&self, expected: (u16, u16)) -> Result<RawFrame> {
        // A resize event may reach the renderer while a request is in
        // flight. Discard the bounded stale frame rather than displaying it
        // under a new input projection. The parent never queues requests.
        for _ in 0..3 {
            let mut socket = &self.stream;
            socket.write_all(b"F")?;
            let mut header = [0; 16];
            socket.read_exact(&mut header)?;
            if &header[..4] != b"RGBA" {
                return Err("private GPU pixel protocol mismatch".into());
            }
            let width = u32::from_le_bytes(header[4..8].try_into().unwrap());
            let height = u32::from_le_bytes(header[8..12].try_into().unwrap());
            let length = u32::from_le_bytes(header[12..16].try_into().unwrap());
            if width == 0
                || height == 0
                || width > u32::from(MAX_W)
                || height > u32::from(MAX_H)
                || width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(length)
            {
                return Err("private GPU frame exceeds bounded dimensions".into());
            }
            let size = (width as u16, height as u16);
            let mut rgba = vec![0; length as usize];
            socket.read_exact(&mut rgba)?;
            if size == expected {
                return RawFrame::new_gpu(size, rgba);
            }
        }
        Err("private GPU did not settle to the requested framebuffer dimensions".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
        let frame = gpu.capture((2, 1)).unwrap();
        assert_eq!(
            frame.rgba(ratatui::layout::Rect::new(0, 0, 2, 1)).as_raw(),
            &[1, 2, 3, 255, 1, 2, 3, 255]
        );
        writer.join().unwrap();
    }
}
