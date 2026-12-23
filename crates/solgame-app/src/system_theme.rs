//! Whether the operating system, or the browser, asks for a dark look. `None`
//! means it gives no answer. The answer may change while Solgame runs, so
//! callers ask every frame.

#[cfg(target_os = "linux")]
pub use linux::dark;
#[cfg(not(target_os = "linux"))]
pub use polled::dark;

/// Desktops on Linux publish the setting through the settings portal, which
/// also tells when it changes. The calls can take long, so a thread makes them.
#[cfg(target_os = "linux")]
mod linux {
    use rustbus::{
        connection::Timeout, message_builder::MarshalledMessage, params::Param, standard_messages,
        MessageBuilder, RpcConn,
    };
    use std::{
        sync::{
            atomic::{AtomicU8, Ordering},
            Once,
        },
        time::Duration,
    };

    const PORTAL: &str = "org.freedesktop.portal.Desktop";
    const SETTINGS: &str = "org.freedesktop.portal.Settings";
    const NAMESPACE: &str = "org.freedesktop.appearance";
    const KEY: &str = "color-scheme";

    /// The number the portal uses: 0 is no preference, 1 dark and 2 light.
    static SCHEME: AtomicU8 = AtomicU8::new(0);

    pub fn dark() -> Option<bool> {
        static START: Once = Once::new();
        START.call_once(|| {
            // Without the thread the answer stays unknown.
            let _ = std::thread::Builder::new()
                .name("system theme".into())
                .spawn(watch);
        });
        preference(SCHEME.load(Ordering::Relaxed))
    }

    pub(super) fn preference(scheme: u8) -> Option<bool> {
        match scheme {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        }
    }

    /// Returns when there is no session bus or no settings portal.
    fn watch() -> Option<()> {
        let mut bus = RpcConn::session_conn(Timeout::Duration(Duration::from_secs(5))).ok()?;
        // Listen first, so that a change during the first question is not lost.
        let rule = format!(
            "type='signal',interface='{SETTINGS}',member='SettingChanged',arg0='{NAMESPACE}'"
        );
        ask(&mut bus, &mut standard_messages::add_match(&rule))?;
        loop {
            SCHEME.store(read(&mut bus)?, Ordering::Relaxed);
            loop {
                let signal = bus.wait_signal(Timeout::Infinite).ok()?;
                if signal.dynheader.member.as_deref() == Some("SettingChanged") {
                    break;
                }
            }
        }
    }

    fn read(bus: &mut RpcConn) -> Option<u8> {
        let mut call = MessageBuilder::new()
            .call("Read")
            .at(PORTAL)
            .on("/org/freedesktop/portal/desktop")
            .with_interface(SETTINGS)
            .build();
        call.body.push_param2(NAMESPACE, KEY).ok()?;
        let answer = ask(bus, &mut call)?.unmarshall_all().ok()?;
        number(answer.params.first()?)
    }

    fn ask(bus: &mut RpcConn, call: &mut MarshalledMessage) -> Option<MarshalledMessage> {
        let serial = bus.send_message(call).ok()?.write_all().ok()?;
        bus.wait_response(serial, Timeout::Duration(Duration::from_secs(25)))
            .ok()
    }

    /// The portal wraps the number in one variant or, for `Read`, in two.
    fn number(param: &Param) -> Option<u8> {
        use rustbus::params::{Base, Container};
        match param {
            Param::Base(Base::Uint32(scheme)) => u8::try_from(*scheme).ok(),
            Param::Container(Container::Variant(inner)) => number(&inner.value),
            _ => None,
        }
    }

    #[test]
    fn only_a_stated_preference_counts() {
        assert_eq!(
            [0, 1, 2, 3].map(preference),
            [None, Some(true), Some(false), None]
        );
    }
}

#[cfg(not(target_os = "linux"))]
mod polled {
    use solgame_app::platform::Instant;
    use std::{cell::Cell, time::Duration};

    const EVERY: Duration = Duration::from_millis(500);

    pub fn dark() -> Option<bool> {
        thread_local! {
            static ANSWER: Cell<Option<(Instant, Option<bool>)>> = const { Cell::new(None) };
        }
        let now = Instant::now();
        if let Some((asked, answer)) = ANSWER.get() {
            if now.saturating_duration_since(asked) < EVERY {
                return answer;
            }
        }
        let answer = ask();
        ANSWER.set(Some((now, answer)));
        answer
    }

    #[cfg(target_arch = "wasm32")]
    fn ask() -> Option<bool> {
        Some(solgame_app::platform::prefers_dark())
    }

    #[cfg(target_os = "windows")]
    #[expect(unsafe_code)]
    fn ask() -> Option<bool> {
        use windows_sys::{
            w,
            Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
        };
        let mut light = 0_u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: the strings are constants, and `size` is that of `light`.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&raw mut light).cast(),
                &mut size,
            )
        };
        (status == 0).then_some(light == 0)
    }

    #[cfg(target_os = "macos")]
    fn ask() -> Option<bool> {
        let app = objc2_app_kit::NSApplication::sharedApplication(objc2::MainThreadMarker::new()?);
        // The names of all dark appearances, also those for higher contrast, say so.
        Some(
            app.effectiveAppearance()
                .name()
                .to_string()
                .contains("Dark"),
        )
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "windows", target_os = "macos")))]
    fn ask() -> Option<bool> {
        None
    }
}
