//! On-disk format for favorite games in the catalog.

use crate::appearance::atomic_save;
use crate::variant::{Variant, VARIANTS};
use std::io::{self, Read};

pub(super) fn read_favorites(path: &std::path::Path) -> io::Result<Vec<bool>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid catalog favorites");
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(vec![false; VARIANTS.len()])
        }
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > 4096 {
        return Err(invalid());
    }
    let mut input = String::new();
    std::fs::File::open(path)?
        .take(4097)
        .read_to_string(&mut input)?;
    if input.len() > 4096 || !input.ends_with('\n') {
        return Err(invalid());
    }
    let mut lines = input.lines();
    if lines.next() != Some("solgame-favorites-v1") {
        return Err(invalid());
    }
    let mut output = vec![false; VARIANTS.len()];
    for line in lines {
        let variant = Variant::from_favorite_key(line).ok_or_else(invalid)?;
        let index = VARIANTS
            .iter()
            .position(|&v| v == variant)
            .ok_or_else(invalid)?;
        if std::mem::replace(&mut output[index], true) {
            return Err(invalid());
        }
    }
    Ok(output)
}

pub(super) fn save_favorites(path: &std::path::Path, value: &[bool]) -> io::Result<()> {
    // Refuse a known malformed or unreadable destination. The rename publishes
    // atomically, but does not serialize independently racing writers.
    read_favorites(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut text = String::from("solgame-favorites-v1\n");
    for (variant, on) in VARIANTS.iter().copied().zip(value.iter().copied()) {
        if on {
            text.push_str(variant.favorite_key());
            text.push('\n');
        }
    }
    atomic_save(path, text.as_bytes())
}
