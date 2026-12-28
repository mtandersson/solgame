use crate::appearance::user_config;
use solgame_app::own_rules::{self, Named};
use std::{
    io::{self, Read},
    path::Path,
};
pub(crate) const FILE: &str = "own-rules.conf";
pub(crate) const MAX_BYTES: u64 = 256 * 1024;

/// Read the saved rules at startup. An unreadable file is left alone.
pub fn load() {
    match user_config(FILE).map(|path| read(&path)) {
        Some(Ok((list, _))) => own_rules::publish(list),
        Some(Err(error)) => eprintln!("Could not read your own rules: {error}"),
        None => (),
    }
}

pub(crate) fn read(path: &Path) -> io::Result<(Vec<Named>, Vec<String>)> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid own-rules list");
    let file = match solgame_app::files::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    if file.take(MAX_BYTES + 1).read_to_string(&mut text)? as u64 > MAX_BYTES {
        return Err(invalid());
    }
    own_rules::decode(&text).ok_or_else(invalid)
}
