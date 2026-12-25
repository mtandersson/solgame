//! Miniquad has already focused its view when the first frame runs.
//! Post native announcements without replacing its Objective-C class.
use objc2::{rc::Retained, runtime::AnyObject, MainThreadMarker};
use objc2_app_kit::{
    NSAccessibilityAnnouncementKey, NSAccessibilityAnnouncementRequestedNotification,
    NSAccessibilityPostNotificationWithUserInfo, NSAccessibilityPriorityKey,
    NSAccessibilityPriorityLevel, NSApplication, NSWindow, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSNumber, NSString};

pub(super) fn voiceover_window() -> Option<Retained<NSWindow>> {
    let main = MainThreadMarker::new()?;
    if !NSWorkspace::sharedWorkspace().isVoiceOverEnabled() {
        return None;
    }
    NSApplication::sharedApplication(main).keyWindow()
}

#[expect(unsafe_code)]
pub(super) fn announce(window: &NSWindow, text: &str) {
    let message = NSString::from_str(text);
    let priority = NSNumber::new_isize(NSAccessibilityPriorityLevel::Medium.0);
    // SAFETY: AppKit exports these immutable keys and the notification name.
    // The main thread holds the key window and both typed values through the call.
    unsafe {
        let info = NSDictionary::<_, AnyObject>::from_slices(
            &[NSAccessibilityAnnouncementKey, NSAccessibilityPriorityKey],
            &[&message, &priority],
        );
        NSAccessibilityPostNotificationWithUserInfo(
            window,
            NSAccessibilityAnnouncementRequestedNotification,
            Some(&info),
        );
    }
}
