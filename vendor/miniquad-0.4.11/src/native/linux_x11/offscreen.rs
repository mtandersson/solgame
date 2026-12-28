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
const MAX_WIDTH: i32 = 3840;
const MAX_HEIGHT: i32 = 2160;
const GL_VERSION: u32 = 0x1F02;
const GL_PACK_ALIGNMENT: u32 = 0x0D05;
const GL_PACK_ROW_LENGTH: u32 = 0x0D02;
const GL_PACK_SKIP_ROWS: u32 = 0x0D03;
const GL_PACK_SKIP_PIXELS: u32 = 0x0D04;
const GL_PIXEL_PACK_BUFFER: u32 = 0x88EB;
const GL_PIXEL_PACK_BUFFER_BINDING: u32 = 0x88ED;
const GL_READ_FRAMEBUFFER: u32 = 0x8CA8;
const GL_READ_FRAMEBUFFER_BINDING: u32 = 0x8CAA;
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
    es3: bool,
}
impl FrameSocket {
    /// Called only with a current pbuffer GPU context. Renderer string is
    /// obtained from that context (never inferred from device availability).
    pub(super) unsafe fn connect() -> io::Result<Self> {
        let path = std::env::var_os(SOCKET_ENV).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "offscreen frame socket missing")
        })?;
        let mut stream = UnixStream::connect(path)?;
        let version = gl::glGetString(GL_VERSION);
        if version.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "GL version unavailable",
            ));
        }
        let version = std::ffi::CStr::from_ptr(version as _).to_bytes();
        let es3 = version.starts_with(b"OpenGL ES 3.");
        if !es3 && !version.starts_with(b"OpenGL ES 2.") {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "unsupported offscreen GLES version",
            ));
        }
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
            es3,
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
            .filter(|_| (1..=MAX_WIDTH).contains(&width) && (1..=MAX_HEIGHT).contains(&height))
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "offscreen frame dimensions")
            })?;
        let mut rgba = vec![0u8; pixels * 4];
        // A tight CPU RGBA8 allocation is safe only with tight pack state.
        // Preserve the actual framebuffer/pack state instead of assuming
        // defaults; ES3 also has row length, skips and pixel-pack buffers.
        let mut binding = 0;
        let mut alignment = 0;
        let mut row_length = 0;
        let mut skip_rows = 0;
        let mut skip_pixels = 0;
        let mut pack_buffer = 0;
        let (target, query) = if self.es3 {
            (GL_READ_FRAMEBUFFER, GL_READ_FRAMEBUFFER_BINDING)
        } else {
            (gl::GL_FRAMEBUFFER, gl::GL_FRAMEBUFFER_BINDING)
        };
        gl::glGetIntegerv(query, &mut binding);
        gl::glGetIntegerv(GL_PACK_ALIGNMENT, &mut alignment);
        gl::glBindFramebuffer(target, 0);
        gl::glPixelStorei(GL_PACK_ALIGNMENT, 1);
        if self.es3 {
            gl::glGetIntegerv(GL_PACK_ROW_LENGTH, &mut row_length);
            gl::glGetIntegerv(GL_PACK_SKIP_ROWS, &mut skip_rows);
            gl::glGetIntegerv(GL_PACK_SKIP_PIXELS, &mut skip_pixels);
            gl::glGetIntegerv(GL_PIXEL_PACK_BUFFER_BINDING, &mut pack_buffer);
            gl::glPixelStorei(GL_PACK_ROW_LENGTH, 0);
            gl::glPixelStorei(GL_PACK_SKIP_ROWS, 0);
            gl::glPixelStorei(GL_PACK_SKIP_PIXELS, 0);
            gl::glBindBuffer(GL_PIXEL_PACK_BUFFER, 0);
        }
        let valid_pack = gl::glGetError() == gl::GL_NO_ERROR;
        if valid_pack {
            gl::glReadPixels(
                0,
                0,
                width,
                height,
                gl::GL_RGBA,
                gl::GL_UNSIGNED_BYTE,
                rgba.as_mut_ptr() as _,
            );
        }
        let read_ok = gl::glGetError() == gl::GL_NO_ERROR;
        if self.es3 {
            gl::glBindBuffer(GL_PIXEL_PACK_BUFFER, pack_buffer as u32);
            gl::glPixelStorei(GL_PACK_ROW_LENGTH, row_length);
            gl::glPixelStorei(GL_PACK_SKIP_ROWS, skip_rows);
            gl::glPixelStorei(GL_PACK_SKIP_PIXELS, skip_pixels);
        }
        gl::glPixelStorei(GL_PACK_ALIGNMENT, alignment);
        gl::glBindFramebuffer(target, binding as u32);
        if !valid_pack || !read_ok || gl::glGetError() != gl::GL_NO_ERROR {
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
