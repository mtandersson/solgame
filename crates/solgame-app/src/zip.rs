//! Just enough of the zip format for sets of card pictures (#895): files that
//! are stored or deflated. Nothing is ever unpacked to disk.
use solgame_core::engine::save::crc32;
use std::io::{Read as _, Write as _};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAZip,
    Damaged,
    /// Locked with a password, or packed in a way that is seldom used.
    Unsupported,
    /// A name that points outside the folder it would be unpacked to.
    UnsafeName,
    TooLarge,
}

const END: &[u8] = b"PK\x05\x06";
const ENTRY: &[u8] = b"PK\x01\x02";
const FILE: &[u8] = b"PK\x03\x04";
const MAX_ENTRIES: usize = 10_000;

fn word(bytes: &[u8], at: usize) -> Option<usize> {
    let bytes = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(bytes.try_into().ok()?).into())
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    let bytes = bytes.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_le_bytes(bytes.try_into().ok()?)).ok()
}

fn part(bytes: &[u8], at: usize, len: usize) -> Option<&[u8]> {
    bytes.get(at..at.checked_add(len)?)
}

/// A file in the zip. Its name uses `/` between folders.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    encrypted: bool,
    method: usize,
    crc: usize,
    packed: usize,
    size: usize,
    offset: usize,
}

pub struct Zip<'a> {
    bytes: &'a [u8],
    pub entries: Vec<Entry>,
    /// Free text about the whole zip.
    pub comment: String,
}

fn unsafe_name(name: &str) -> bool {
    name.starts_with('/')
        || name.contains('\0')
        || name.as_bytes().get(1) == Some(&b':')
        || name.split('/').any(|folder| folder == "..")
}

impl<'a> Zip<'a> {
    pub fn read(bytes: &'a [u8]) -> Result<Self, Error> {
        if !bytes.starts_with(b"PK") {
            return Err(Error::NotAZip);
        }
        // The list of files is at the end, before a comment of any length.
        let earliest = bytes.len().saturating_sub(22 + usize::from(u16::MAX));
        let end = (earliest..=bytes.len().saturating_sub(22))
            .rev()
            .find(|&at| {
                bytes[at..].starts_with(END)
                    && word(bytes, at + 20).is_some_and(|len| at + 22 + len == bytes.len())
            })
            .ok_or(Error::Damaged)?;
        let count = word(bytes, end + 10).ok_or(Error::Damaged)?;
        if count > MAX_ENTRIES {
            return Err(Error::TooLarge);
        }
        let mut at = long(bytes, end + 16).ok_or(Error::Damaged)?;
        let mut entries = Vec::new();
        for _ in 0..count {
            let (entry, next) = Self::entry(bytes, at).ok_or(Error::Damaged)?;
            if unsafe_name(&entry.name) {
                return Err(Error::UnsafeName);
            }
            entries.push(entry);
            at = next;
        }
        Ok(Self {
            bytes,
            entries,
            comment: String::from_utf8_lossy(&bytes[end + 22..]).into_owned(),
        })
    }

    fn entry(bytes: &[u8], at: usize) -> Option<(Entry, usize)> {
        let head = part(bytes, at, 46).filter(|head| head.starts_with(ENTRY))?;
        let len = word(head, 28)?;
        let name = String::from_utf8_lossy(part(bytes, at + 46, len)?).replace('\\', "/");
        let entry = Entry {
            name,
            encrypted: word(head, 8)? & 1 != 0,
            method: word(head, 10)?,
            crc: long(head, 16)?,
            packed: long(head, 20)?,
            size: long(head, 24)?,
            offset: long(head, 42)?,
        };
        Some((entry, at + 46 + len + word(head, 30)? + word(head, 32)?))
    }

    /// The content of a file with at most `limit` bytes.
    pub fn unpack(&self, entry: &Entry, limit: usize) -> Result<Vec<u8>, Error> {
        if entry.encrypted {
            return Err(Error::Unsupported);
        }
        if entry.size > limit {
            return Err(Error::TooLarge);
        }
        let packed = part(self.bytes, entry.offset, 30)
            .filter(|head| head.starts_with(FILE))
            .and_then(|head| {
                let start = entry.offset + 30 + word(head, 26)? + word(head, 28)?;
                part(self.bytes, start, entry.packed)
            })
            .ok_or(Error::Damaged)?;
        let mut content = Vec::new();
        match entry.method {
            0 => content.extend_from_slice(packed),
            8 => {
                // The size it claims may be wrong, so it is not trusted here.
                flate2::read::DeflateDecoder::new(packed)
                    .take(entry.size as u64 + 1)
                    .read_to_end(&mut content)
                    .map_err(|_| Error::Damaged)?;
            }
            _ => return Err(Error::Unsupported),
        }
        let whole = content.len() == entry.size && crc32(&content) as usize == entry.crc;
        whole.then_some(content).ok_or(Error::Damaged)
    }
}

/// Pack files whose names are plain ASCII. A comment is cut at 255 bytes.
pub fn write(files: &[(String, Vec<u8>)], comment: &str) -> Vec<u8> {
    let (mut zip, mut list) = (Vec::new(), Vec::new());
    for (name, content) in files {
        let mut packer =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        // Writing to memory cannot fail.
        let _ = packer.write_all(content);
        let packed = packer.finish().unwrap_or_default();
        let mut facts = Vec::new();
        // Version 2.0, no flags, deflated, and midnight on 1 January 1980.
        for value in [20_u16, 0, 8, 0, 0x21] {
            facts.extend(value.to_le_bytes());
        }
        for value in [crc32(content), packed.len() as u32, content.len() as u32] {
            facts.extend(value.to_le_bytes());
        }
        facts.extend((name.len() as u16).to_le_bytes());
        facts.extend([0, 0]);
        list.extend(ENTRY);
        list.extend(20_u16.to_le_bytes());
        list.extend(&facts);
        list.extend([0; 10]);
        list.extend((zip.len() as u32).to_le_bytes());
        list.extend(name.as_bytes());
        zip.extend(FILE);
        zip.extend(facts);
        zip.extend(name.as_bytes());
        zip.extend(packed);
    }
    let mut end = comment.len().min(255);
    while !comment.is_char_boundary(end) {
        end -= 1;
    }
    let start = zip.len() as u32;
    let size = list.len() as u32;
    zip.extend(list);
    zip.extend(END);
    zip.extend([0; 4]);
    for _ in 0..2 {
        zip.extend((files.len() as u16).to_le_bytes());
    }
    zip.extend(size.to_le_bytes());
    zip.extend(start.to_le_bytes());
    zip.extend((end as u16).to_le_bytes());
    zip.extend(&comment.as_bytes()[..end]);
    zip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        let files = [
            ("AS.svg".to_owned(), vec![b'a'; 5000]),
            ("deck/10H.png".to_owned(), (0..=255).collect()),
        ];
        write(&files, "My deck")
    }

    #[test]
    fn what_is_written_reads_back() {
        let bytes = sample();
        let zip = Zip::read(&bytes).unwrap();
        assert_eq!(zip.comment, "My deck");
        assert_eq!(zip.entries[0].name, "AS.svg");
        assert_eq!(zip.unpack(&zip.entries[0], 5000).unwrap(), [b'a'; 5000]);
        assert_eq!(zip.unpack(&zip.entries[0], 4999), Err(Error::TooLarge));
        let numbers: Vec<u8> = (0..=255).collect();
        assert_eq!(zip.unpack(&zip.entries[1], 5000).unwrap(), numbers);
    }

    #[test]
    fn names_that_leave_the_folder_are_refused() {
        for name in [
            "../AS.svg",
            "a/../../AS.svg",
            "/AS.svg",
            "C:/AS.svg",
            "..\\AS.svg",
        ] {
            let bytes = write(&[(name.to_owned(), vec![1])], "");
            assert_eq!(Zip::read(&bytes).err(), Some(Error::UnsafeName), "{name}");
        }
        let bytes = write(&[("a..b/AS.svg".to_owned(), vec![1])], "");
        assert!(Zip::read(&bytes).is_ok());
    }

    #[test]
    fn damage_anywhere_never_panics_or_changes_the_content() {
        let whole = sample();
        assert_eq!(Zip::read(b"text").err(), Some(Error::NotAZip));
        for at in 0..whole.len() {
            let mut bytes = whole.clone();
            bytes[at] ^= 0xff;
            for bytes in [&bytes[..], &whole[..at]] {
                let Ok(zip) = Zip::read(bytes) else { continue };
                for entry in &zip.entries {
                    if let Ok(content) = zip.unpack(entry, 10_000) {
                        assert!(content.len() == 5000 || content.len() == 256);
                    }
                }
            }
        }
    }
}
