//! In a file of its own, because the environment belongs to the whole process.
//! A mistake here would look as if every saved deal and setting were gone.
#![cfg(target_os = "linux")]
use solgame_app::files::{config_dir, data_dir};
use std::{env, path::Path};

#[test]
fn the_players_files_stay_where_they_have_always_been() {
    let folders = |config: &str, data: &str| {
        assert_eq!(config_dir().as_deref(), Some(Path::new(config)));
        assert_eq!(data_dir().as_deref(), Some(Path::new(data)));
    };
    env::set_var("HOME", "/home/ann");
    env::remove_var("XDG_CONFIG_HOME");
    env::remove_var("XDG_DATA_HOME");
    let usual = (
        "/home/ann/.config/solgame",
        "/home/ann/.local/share/solgame",
    );
    folders(usual.0, usual.1);
    // The standard says to ignore a path that is not absolute.
    env::set_var("XDG_CONFIG_HOME", "config");
    env::set_var("XDG_DATA_HOME", "");
    folders(usual.0, usual.1);
    env::set_var("XDG_CONFIG_HOME", "/c");
    env::set_var("XDG_DATA_HOME", "/d");
    folders("/c/solgame", "/d/solgame");
    for name in ["HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME"] {
        env::remove_var(name);
    }
    assert_eq!((config_dir(), data_dir()), (None, None));
}
