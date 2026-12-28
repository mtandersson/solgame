//! Solgame experimental Linux pbuffer frame-request protocol. No window
//! pixels are captured. One outstanding request, one complete RGBA frame,
//! and a writer thread that never blocks the GUI render thread.
use crate::native::gl;
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender, TrySendError},
        Arc,
    },
    thread,
};

const SOCKET_ENV: &str = "MINIQUAD_OFFSCREEN_FRAME_SOCKET";
const MAX_PIXELS: usize = 3840 * 2160;
const GL_RENDERER: u32 = 0x1F01;
struct Frame {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}
pub(super) struct FrameSocket {
    request: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
    send: SyncSender<Frame>,
}
impl FrameSocket {
    /// Called only with a current pbuffer GPU context. Renderer string is
    /// obtained from that context (never inferred from device availability).
    pub(super) unsafe fn connect() -> io::Result<Self> {
        let path = std::env::var_os(SOCKET_ENV).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "offscreen frame socket missing")
        })?;
        let mut stream = UnixStream::connect(path)?;
        let ptr = gl::glGetString(GL_RENDERER);
        if ptr.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "GL renderer unavailable",
            ));
        }
        let renderer = std::ffi::CStr::from_ptr(ptr as _).to_bytes();
        if renderer.is_empty() || renderer.len() > 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid GL renderer",
            ));
        }
        stream.write_all(b"MQFP1")?;
        stream.write_all(&(renderer.len() as u16).to_le_bytes())?;
        stream.write_all(renderer)?;
        let request = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicBool::new(true));
        let (send, receive) = mpsc::sync_channel::<Frame>(1);
        let asked = Arc::clone(&request);
        let connected = Arc::clone(&alive);
        thread::Builder::new()
            .name("miniquad-frame-socket".into())
            .spawn(move || {
                // The parent requests only when ready to consume the next fresh
                // image. At most one GPU read and one frame write are in flight.
                loop {
                    let mut command = [0];
                    if stream.read_exact(&mut command).is_err() || command != [b'F'] {
                        break;
                    }
                    asked.store(true, Ordering::Release);
                    let frame = match receive.recv() {
                        Ok(frame) => frame,
                        Err(_) => break,
                    };
                    let result = stream
                        .write_all(b"RGBA")
                        .and_then(|_| stream.write_all(&frame.width.to_le_bytes()))
                        .and_then(|_| stream.write_all(&frame.height.to_le_bytes()))
                        .and_then(|_| stream.write_all(&(frame.rgba.len() as u32).to_le_bytes()))
                        .and_then(|_| stream.write_all(&frame.rgba));
                    if result.is_err() {
                        break;
                    }
                }
                connected.store(false, Ordering::Release);
            })?;
        Ok(Self {
            request,
            alive,
            send,
        })
    }

    /// The caller has finished the actual application's frame in its pbuffer.
    /// No GL readback when the consumer has not asked for a frame.
    pub(super) unsafe fn capture_if_requested(&self, width: i32, height: i32) -> io::Result<()> {
        if !self.alive.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "offscreen frame consumer gone",
            ));
        }
        if !self.request.swap(false, Ordering::AcqRel) {
            return Ok(());
        }
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .filter(|&n| width > 0 && height > 0 && n <= MAX_PIXELS)
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "offscreen frame dimensions")
            })?;
        let mut rgba = vec![0u8; pixels * 4];
        // Read the default pbuffer even if the application has left a render
        // target bound. Restore the exact GL binding to preserve the renderer's
        // state cache. RGBA8 rows are always aligned to four bytes.
        let mut previous = 0;
        gl::glGetIntegerv(gl::GL_FRAMEBUFFER_BINDING, &mut previous);
        if previous != 0 {
            gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, 0);
        }
        gl::glReadPixels(
            0,
            0,
            width,
            height,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            rgba.as_mut_ptr() as _,
        );
        if previous != 0 {
            gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, previous as u32);
        }
        if gl::glGetError() != gl::GL_NO_ERROR {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "offscreen GL readback failed",
            ));
        }
        let frame = Frame {
            width: width as u32,
            height: height as u32,
            rgba,
        };
        match self.send.try_send(frame) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "more than one offscreen frame requested",
            )),
            Err(TrySendError::Disconnected(_)) => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "offscreen frame writer gone",
            )),
        }
    }
}
