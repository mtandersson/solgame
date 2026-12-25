//! In a file of its own, because the time zone belongs to the whole process.
#![cfg(unix)]
use solgame_app::platform::local_time;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn local_time_follows_daylight_saving() {
    // Stockholm: summer time from 2026-03-29 01:00 to 2026-10-25 01:00 UTC.
    std::env::set_var("TZ", "CET-1CEST,M3.5.0,M10.5.0/3");
    let hours_ahead = |seconds| {
        let time = UNIX_EPOCH + Duration::from_secs(seconds);
        local_time(time).duration_since(time).unwrap().as_secs() / 3600
    };
    let (spring, autumn) = (1_774_746_000, 1_792_890_000);
    assert_eq!((hours_ahead(spring - 1), hours_ahead(spring)), (1, 2));
    assert_eq!((hours_ahead(autumn - 1), hours_ahead(autumn)), (2, 1));
}
