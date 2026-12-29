//! The player's own card faces (#895). A set comes from a zip or a folder with
//! one picture per card, named by rank and suit. Solgame keeps its own copy: a
//! zip where drawings stay as they are and photos have the size of a card.
//! Cards that a set lacks are drawn like the Traditional deck.
use crate::{
    appearance::{atomic_save, user_config},
    own_picture::{self, card_shape, painted_card, upload},
    zip::{self, Zip},
};
use image::{RgbImage, RgbaImage};
use macroquad::prelude::*;
use solgame_app::files as fs;
use solgame_core::{Card, Rank, Suit};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    mem::ManuallyDrop,
    path::{Path, PathBuf},
};

/// How many sets there is room for.
pub const PLACES: usize = 4;
pub const CARDS: usize = 52;
const SUITS: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];
/// A card in a texture: the shape of 96 x 134, large enough for a 4K screen.
const SIZE: (u32, u32) = (400, 558);
const GAP: u32 = 8;
/// One texture holds a suit. A power of two, so that every browser can make
/// smaller copies of it.
const PAGE: u32 = 2048;
const COLUMNS: u32 = 5;
/// Limits for what is unpacked, so that a small file cannot fill the memory.
const MAX_FILE: usize = 16 * 1024 * 1024;
const MAX_UNPACKED: usize = 128 * 1024 * 1024;
const MAX_ZIP: u64 = 64 * 1024 * 1024;
/// All sets and pictures fit in one backup with this.
const MAX_KEPT: usize = 6 * 1024 * 1024;
/// How far down the corner rank and suit reach when that cannot be measured.
const USUAL_CORNER: f32 = 0.27;
/// The same for the cards that Solgame draws.
const OWN_CORNER: f32 = crate::art::DRAWN_CORNER;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unreadable,
    Zip(zip::Error),
    NoCards,
    TooLarge,
    /// The file that cannot be used, and why.
    Picture(String, own_picture::Error),
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Self::Unreadable => "Could not read these files.".into(),
            Self::Zip(zip::Error::NotAZip) => "This is not a zip file.".into(),
            Self::Zip(zip::Error::Damaged) => "This zip file is damaged.".into(),
            Self::Zip(zip::Error::Unsupported) => {
                "This zip has a password or an unusual packing.".into()
            }
            Self::Zip(zip::Error::UnsafeName) => {
                "This zip has unsafe file paths and was not used.".into()
            }
            Self::NoCards => "No cards found. Name them like ace_of_spades.svg or 10H.svg.".into(),
            Self::Zip(zip::Error::TooLarge) | Self::TooLarge => "These cards are too large.".into(),
            Self::Picture(name, error) => {
                let why = match error {
                    own_picture::Error::TooLarge => "is too large",
                    own_picture::Error::NotAPicture => "is not a picture",
                    _ => "is damaged",
                };
                format!("{name} {why}. Nothing was added.")
            }
        }
    }
}

fn number(card: Card) -> usize {
    let suit = SUITS.iter().position(|&suit| suit == card.suit);
    suit.unwrap_or(0) * 13 + usize::from(card.rank.value() - 1)
}

pub fn card(number: usize) -> Card {
    Card {
        suit: SUITS[number / 13],
        rank: Rank::ALL[number % 13],
    }
}

/// The parts of a name: words, numbers, and `cardSpades` as two words.
fn tokens(name: &str) -> Vec<String> {
    let mut tokens = vec![String::new()];
    let mut before = ' ';
    for c in name.chars() {
        let new = c.is_ascii_digit() != before.is_ascii_digit()
            || before.is_lowercase() && c.is_uppercase();
        if new || !c.is_alphanumeric() {
            tokens.push(String::new());
        }
        if let Some(token) = tokens.last_mut().filter(|_| c.is_alphanumeric()) {
            token.extend(c.to_lowercase());
        }
        before = c;
    }
    tokens.retain(|token| !token.is_empty());
    tokens
}

fn suit_word(token: &str) -> Option<usize> {
    const WORDS: [&str; 4] = ["spade", "heart", "diamond", "club"];
    let token = token.strip_suffix('s').unwrap_or(token);
    WORDS.iter().position(|&word| word == token)
}

fn rank_word(token: &str) -> Option<usize> {
    const WORDS: [&str; 13] = [
        "ace", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
        "queen", "king",
    ];
    WORDS.iter().position(|&word| word == token)
}

/// `K`, `7`, `10` and `T`; numbers go up to 13, and 14 is an ace.
fn short_rank(token: &str) -> Option<usize> {
    match token {
        "a" => Some(0),
        "t" => Some(9),
        "j" => Some(10),
        "q" => Some(11),
        "k" => Some(12),
        _ => match token.parse::<usize>().ok()? {
            14 => Some(0),
            n => (1..=13).contains(&n).then(|| n - 1),
        },
    }
}

fn short_suit(token: &str) -> Option<usize> {
    ["s", "h", "d", "c"].iter().position(|&word| word == token)
}

/// `KS` and `SK`.
fn pair(token: &str) -> Option<(usize, usize)> {
    if token.len() != 2 || !token.is_ascii() {
        return None;
    }
    let (a, b) = token.split_at(1);
    let one = short_rank(a).zip(short_suit(b));
    one.or_else(|| short_rank(b).zip(short_suit(a)))
}

/// The one value that is named, if there is just one.
fn only(mut found: impl Iterator<Item = usize>) -> Option<usize> {
    let first = found.next()?;
    found.all(|other| other == first).then_some(first)
}

/// Which card a name without its ending means. Clear words count first, so the
/// 2 in `king_of_hearts2` is not a rank.
fn card_in(name: &str) -> Option<usize> {
    // As in `7S (1).png`, which a browser writes for a second copy.
    let name = name.split(" (").next().unwrap_or(name);
    let all = tokens(name);
    let tokens = || all.iter().map(String::as_str);
    if let Some((rank, suit)) = tokens().find_map(pair) {
        if !tokens().any(|t| suit_word(t).is_some()) {
            return Some(suit * 13 + rank);
        }
    }
    let either = |long: fn(&str) -> Option<usize>, short: fn(&str) -> Option<usize>| {
        if tokens().any(|token| long(token).is_some()) {
            only(tokens().filter_map(long))
        } else {
            only(tokens().filter_map(short))
        }
    };
    let suit = either(suit_word, short_suit)?;
    let rank = either(rank_word, short_rank).or_else(|| {
        // Of several numbers, the one before "of" or beside the suit counts.
        let at = |place: Option<usize>| short_rank(all.get(place?)?);
        if let Some(of) = tokens().position(|token| token == "of") {
            return at(of.checked_sub(1));
        }
        let suit = tokens().position(|t| suit_word(t).or_else(|| short_suit(t)).is_some())?;
        only(
            [at(suit.checked_sub(1)), at(Some(suit + 1))]
                .into_iter()
                .flatten(),
        )
    });
    Some(suit * 13 + rank?)
}

/// The number of the card in the picture file at `path`, by its name or that
/// of its folder and itself, as in `hearts/7.svg`.
fn card_at(path: &str) -> Option<usize> {
    if path.starts_with("__MACOSX/") {
        return None;
    }
    let (folder, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (stem, ending) = file.rsplit_once('.')?;
    let known = own_picture::EXTENSIONS
        .iter()
        .any(|known| ending.eq_ignore_ascii_case(known));
    if !known || stem.is_empty() || stem.starts_with('.') {
        return None;
    }
    // As in `10H@2x.png`.
    let stem = stem.split('@').next().unwrap_or(stem);
    let folder = folder.rsplit('/').next().unwrap_or(folder);
    card_in(stem).or_else(|| card_in(&format!("{folder} {stem}")))
}

/// The file to use for every card. A drawing goes before a photo, and a plain
/// name before one with additions.
fn choose<T>(files: impl IntoIterator<Item = (String, T)>) -> BTreeMap<usize, (String, T)> {
    let order = |name: &str| {
        let ending = name.rsplit('.').next().unwrap_or("").to_lowercase();
        (!ending.starts_with("svg"), name.len(), name.to_owned())
    };
    let mut cards = BTreeMap::<usize, (String, T)>::new();
    for (name, file) in files {
        let Some(card) = card_at(&name) else { continue };
        if cards
            .get(&card)
            .is_none_or(|(other, _)| order(&name) < order(other))
        {
            cards.insert(card, (name, file));
        }
    }
    cards
}

/// The files in a folder, and in folders such as `hearts` or `svg` there.
fn files_in(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    const MOST: usize = 5000;
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)?.flatten().take(MOST) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if !path.is_dir() {
            files.push((name, path));
            continue;
        }
        // Any other folder may hold a deck of its own.
        let inside = matches!(&tokens(&name)[..], [word]
            if suit_word(word).is_some() || own_picture::EXTENSIONS.contains(&word.as_str()));
        if inside {
            for entry in fs::read_dir(&path)
                .into_iter()
                .flatten()
                .flatten()
                .take(MOST)
            {
                let file = entry.file_name().to_string_lossy().into_owned();
                files.push((format!("{name}/{file}"), entry.path()));
            }
        }
    }
    Ok(files)
}

/// How many cards could be read from a folder, judged by the names.
pub fn count_in_folder(folder: &Path) -> usize {
    files_in(folder).map_or(0, |files| choose(files).len())
}

/// The cards of a set as textures.
pub struct Deck {
    pages: [Texture2D; 4],
    /// One bit for every card there is.
    there: u64,
    /// The share of a card above the bottom of its corner suit.
    corner: f32,
}

fn place(number: usize) -> (u32, u32) {
    let at = number as u32 % 13;
    let half = GAP / 2;
    (
        half + at % COLUMNS * (SIZE.0 + GAP),
        half + at / COLUMNS * (SIZE.1 + GAP),
    )
}

impl Deck {
    pub fn has(&self, number: usize) -> bool {
        self.there >> number & 1 == 1
    }

    /// Draw a card; `false` if the set lacks it.
    pub fn draw(&self, r: Rect, card: Card) -> bool {
        let number = number(card);
        if !self.has(number) {
            return false;
        }
        let (x, y) = place(number);
        let size = vec2(SIZE.0 as f32, SIZE.1 as f32);
        draw_texture_ex(
            &self.pages[number / 13],
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(r.size()),
                source: Some(Rect::new(x as f32, y as f32, size.x, size.y)),
                ..Default::default()
            },
        );
        true
    }
}

/// How far down the corner suit of a Two or Three reaches: the second thing
/// from the top along the left edge, below the rank.
fn corner_end(picture: &RgbImage) -> Option<f32> {
    let (w, h) = picture.dimensions();
    let inked = |y: u32| {
        (w * 4 / 100..w * 22 / 100).any(|x| picture.get_pixel(x, y).0.into_iter().min() < Some(150))
    };
    let (mut groups, mut start) = (0, None);
    for y in h * 2 / 100..h / 2 {
        match (start, inked(y)) {
            (None, true) => start = Some(y),
            (Some(from), false) => {
                start = None;
                groups += u32::from(y - from > h * 3 / 100);
                if groups == 2 {
                    return Some(y as f32 / h as f32).filter(|end| (0.12..0.42).contains(end));
                }
            }
            _ => (),
        }
    }
    None
}

/// A set that has been read but not stored.
pub struct NewSet {
    pub name: String,
    pub deck: Deck,
    kept: Vec<u8>,
}

type Files = BTreeMap<usize, (String, Vec<u8>)>;

/// Paint the cards. Also gives the pictures before their corners were cut.
fn paint(files: &Files) -> Result<(Deck, BTreeMap<usize, RgbImage>), Error> {
    let mut pictures = BTreeMap::new();
    for (&number, (name, bytes)) in files {
        // The files can come from anywhere; a decoder's bug must not end the game.
        let picture = std::panic::catch_unwind(|| painted_card(bytes, SIZE.0, SIZE.1))
            .unwrap_or(Err(own_picture::Error::Damaged))
            .map_err(|error| {
                let file = name.rsplit('/').next().unwrap_or(name);
                Error::Picture(file.to_owned(), error)
            })?;
        pictures.insert(number, picture);
    }
    let mut corners: Vec<f32> = pictures
        .iter()
        .filter(|(&number, _)| matches!(number % 13, 1 | 2))
        .filter_map(|(_, picture)| corner_end(picture))
        .collect();
    corners.sort_by(f32::total_cmp);
    let corner = corners.get(corners.len() / 2).copied();
    let pages = std::array::from_fn(|suit| {
        let mut page = RgbaImage::new(PAGE, PAGE);
        for (&number, picture) in pictures.range(13 * suit..13 * (suit + 1)) {
            let (x, y) = place(number);
            image::imageops::replace(&mut page, &card_shape(picture), x.into(), y.into());
        }
        let texture = upload(&page);
        crate::render_gl::enable_mipmaps(&texture);
        texture
    });
    let deck = Deck {
        pages,
        there: files.keys().fold(0, |there, number| there | 1 << number),
        corner: if files.len() < CARDS {
            // Solgame's own cards stand in for the others and must show theirs.
            corner.unwrap_or(USUAL_CORNER).max(OWN_CORNER)
        } else {
            corner.unwrap_or(USUAL_CORNER)
        },
    };
    Ok((deck, pictures))
}

/// The copy that Solgame keeps.
fn pack(name: &str, files: &Files, pictures: &BTreeMap<usize, RgbImage>) -> Result<Vec<u8>, Error> {
    // Drawings stay as they are unless they are huge.
    for (drawings, quality) in [(true, 90), (false, 90), (false, 70)] {
        let mut packed = Vec::new();
        for (&number, (_, bytes)) in files {
            let Card { suit, rank } = card(number);
            let letter = ["S", "H", "D", "C"][SUITS.iter().position(|&s| s == suit).unwrap_or(0)];
            let card = format!("{}{letter}", crate::art::rank_label(rank.value()));
            if drawings && own_picture::is_svg(bytes) {
                packed.push((card + ".svg", bytes.clone()));
                continue;
            }
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality)
                .encode_image(&pictures[&number])
                .map_err(|_| Error::TooLarge)?;
            packed.push((card + ".jpg", jpeg));
        }
        let zip = zip::write(&packed, name);
        if zip.len() <= MAX_KEPT {
            return Ok(zip);
        }
    }
    Err(Error::TooLarge)
}

fn unpack(bytes: &[u8]) -> Result<(String, Files), Error> {
    let zip = Zip::read(bytes).map_err(Error::Zip)?;
    let entries = zip.entries.iter().map(|entry| (entry.name.clone(), entry));
    let mut left = MAX_UNPACKED;
    let mut files = Files::new();
    for (number, (name, entry)) in choose(entries) {
        let content = zip.unpack(entry, MAX_FILE.min(left)).map_err(Error::Zip)?;
        left -= content.len();
        files.insert(number, (name, content));
    }
    Ok((zip.comment, files))
}

fn read_zip(path: &Path) -> Result<Vec<u8>, Error> {
    let size = fs::File::open(path)
        .and_then(|file| file.metadata())
        .map_err(|_| Error::Unreadable)?
        .len();
    if size > MAX_ZIP {
        return Err(Error::TooLarge);
    }
    fs::read(path).map_err(|_| Error::Unreadable)
}

fn read_folder(folder: &Path) -> Result<Files, Error> {
    let mut left = MAX_UNPACKED as u64;
    let mut files = Files::new();
    for (number, (name, path)) in choose(files_in(folder).map_err(|_| Error::Unreadable)?) {
        let size = fs::File::open(&path)
            .and_then(|file| file.metadata())
            .map_err(|_| Error::Unreadable)?
            .len();
        if size > left.min(MAX_FILE as u64) {
            return Err(Error::TooLarge);
        }
        left -= size;
        let bytes = fs::read(&path).map_err(|_| Error::Unreadable)?;
        files.insert(number, (name, bytes));
    }
    Ok(files)
}

impl NewSet {
    fn new(name: &str, files: &Files) -> Result<Self, Error> {
        if files.is_empty() {
            return Err(Error::NoCards);
        }
        let name: String = name.chars().filter(|c| !c.is_control()).take(24).collect();
        let name = unused_name(match name.trim() {
            "" => "Your cards",
            name => name,
        });
        let (deck, pictures) = paint(files)?;
        let kept = pack(&name, files, &pictures)?;
        Ok(Self { name, deck, kept })
    }

    /// Read a zip that has no name of its own, as in a browser.
    pub fn from_zip(bytes: &[u8], name: &str) -> Result<Self, Error> {
        Self::new(name, &unpack(bytes)?.1)
    }

    /// Read a zip file or a folder of pictures.
    pub fn open(path: &Path) -> Result<Self, Error> {
        if path.is_dir() {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            return Self::new(&name, &read_folder(path)?);
        }
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Self::from_zip(&read_zip(path)?, &name)
    }
}

/// Sets that were used last, with `None` for one that cannot be read.
type Loaded = [Option<(u8, Option<Deck>)>; 2];

struct State {
    /// The names of the stored sets, read when they are first needed.
    names: Option<[Option<String>; PLACES]>,
    /// At most the set in play and the one that is looked at.
    decks: Loaded,
}

thread_local! {
    // As for the built-in faces, GL may be gone before these are destroyed.
    static STATE: ManuallyDrop<RefCell<State>> =
        const { ManuallyDrop::new(RefCell::new(State { names: None, decks: [None, None] })) };
}

fn path(place: u8) -> Option<PathBuf> {
    user_config(&format!("own-faces-{}.zip", place + 1))
}

fn stored(place: u8) -> Option<Vec<u8>> {
    let path = path(place)?;
    fs::symlink_metadata(&path).ok()?;
    read_zip(&path)
        .inspect_err(|error| eprintln!("{}: {}", path.display(), error.message()))
        .ok()
}

fn names<T>(read: impl FnOnce(&mut [Option<String>; PLACES]) -> T) -> T {
    STATE.with(|state| {
        read(state.borrow_mut().names.get_or_insert_with(|| {
            std::array::from_fn(|place| {
                // A file that cannot be read keeps its place, or the next set
                // would be written over it.
                fs::symlink_metadata(path(place as u8)?).ok()?;
                let bytes = stored(place as u8).unwrap_or_default();
                Some(Zip::read(&bytes).map_or_else(|_| "Damaged cards".into(), |zip| zip.comment))
            })
        }))
    })
}

/// `name`, with a number after it if another set has it.
fn unused_name(name: &str) -> String {
    let numbered = (2..).map(|number| format!("{name} {number}"));
    names(|names| {
        std::iter::once(name.to_owned())
            .chain(numbered)
            .find(|name| !names.iter().flatten().any(|taken| taken == name))
    })
    .unwrap_or_default()
}

/// The places that hold a set.
pub fn places() -> Vec<u8> {
    names(|names| {
        (0..PLACES as u8)
            .filter(|&place| names[usize::from(place)].is_some())
            .collect()
    })
}

pub fn name(place: u8) -> String {
    names(|names| names[usize::from(place)].clone()).unwrap_or_else(|| "Your cards".into())
}

fn with_deck<T>(place: u8, read: impl FnOnce(&Deck) -> T) -> Option<T> {
    STATE.with(|state| {
        let decks = &mut state.borrow_mut().decks;
        let is_first = |decks: &Loaded| matches!(decks[0], Some((first, _)) if first == place);
        if !is_first(decks) {
            decks.swap(0, 1);
        }
        if !is_first(decks) {
            let deck = stored(place).and_then(|bytes| {
                unpack(&bytes)
                    .and_then(|(_, files)| paint(&files))
                    .inspect_err(|error| eprintln!("Own cards: {}", error.message()))
                    .ok()
            });
            decks[0] = Some((place, deck.map(|(deck, _)| deck)));
        }
        let (_, deck) = decks[0].as_ref()?;
        deck.as_ref().map(read)
    })
}

/// Whether the set can be drawn.
pub fn has(place: u8) -> bool {
    with_deck(place, |_| ()).is_some()
}

pub fn draw(r: Rect, card: Card, place: u8) -> bool {
    with_deck(place, |deck| deck.draw(r, card)).unwrap_or(false)
}

pub fn corner(place: u8) -> Option<f32> {
    with_deck(place, |deck| deck.corner)
}

/// Whether another set can be added.
pub fn has_room() -> bool {
    places().len() < PLACES
}

/// Store a set in a free place.
pub fn add(set: NewSet) -> std::io::Result<u8> {
    let place = store(set.name, &set.kept)?;
    STATE.with(|state| {
        let decks = &mut state.borrow_mut().decks;
        // What was known about this place is out of date.
        for deck in decks.iter_mut() {
            deck.take_if(|(old, _)| *old == place);
        }
        decks.swap(0, 1);
        decks[0] = Some((place, Some(set.deck)));
    });
    Ok(place)
}

fn store(name: String, kept: &[u8]) -> std::io::Result<u8> {
    let taken = places();
    let place = (0..PLACES as u8)
        .find(|place| !taken.contains(place))
        .ok_or_else(|| std::io::Error::other("No room for more cards"))?;
    let path = path(place).ok_or_else(|| std::io::Error::other("No user data directory"))?;
    atomic_save(&path, kept)?;
    names(|names| names[usize::from(place)] = Some(name));
    Ok(place)
}

/// Delete Solgame's copy of a set.
pub fn remove(place: u8) -> std::io::Result<()> {
    if let Some(path) = path(place) {
        match fs::remove_file(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            removed => removed?,
        }
    }
    names(|names| names[usize::from(place)] = None);
    STATE.with(|state| {
        for deck in state.borrow_mut().decks.iter_mut() {
            deck.take_if(|(old, _)| *old == place);
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn named(name: &str) -> Option<String> {
        let Card { suit, rank } = card(card_at(name)?);
        Some(format!("{suit:?} {}", rank.value()))
    }

    #[test]
    fn cards_are_found_by_the_usual_names() {
        for (names, card) in [
            (
                "ace_of_spades.svg AS.svg as.png sA.png 1S.png spades-1.svg cardSpadesA.png \
                 Spades/ace.svg spades/01.svg English_pattern_ace_of_spades.svg AceOfSpades.webp \
                 deck/svg/spade_14.svg",
                "Spades 1",
            ),
            (
                "10_of_hearts.svg 10H.svg TH.svg ht.png hearts_ten.png cardHearts10.png \
                 10H@2x.png 10_of_hearts_1.svg hearts_10_v2.svg hearts/10.jpg h10.bmp",
                "Hearts 10",
            ),
            (
                "king_of_diamonds2.svg KD.svg diamonds_13.png diamond-k.png kd.SVGZ",
                "Diamonds 13",
            ),
            ("2_of_clubs.svg 2c.png clubs/2.svg club_02.png", "Clubs 2"),
        ] {
            for name in names.split_whitespace() {
                assert_eq!(named(name).as_deref(), Some(card), "{name}");
            }
        }
        assert_eq!(named("7S (1).png").as_deref(), Some("Spades 7"));
        assert_eq!(named("2_of_clubs (1).svg").as_deref(), Some("Clubs 2"));
        for name in [
            "back.svg",
            "red_joker.svg",
            "1B.svg",
            "AS.txt",
            "AS",
            "spades.svg",
            "7.svg",
            "ace_of_spades_and_hearts.svg",
            "__MACOSX/AS.svg",
            "._AS.svg",
            ".AS.svg",
            "99S.svg",
        ] {
            assert_eq!(named(name), None, "{name}");
        }
    }

    #[test]
    fn a_drawing_goes_before_a_photo_and_a_plain_name_before_others() {
        let files = [
            "KS.png",
            "king_of_spades2.svg",
            "king_of_spades.svg",
            "readme.txt",
        ];
        let chosen = choose(files.map(|name| (name.to_owned(), ())));
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[&12].0, "king_of_spades.svg");
    }

    #[test]
    fn every_card_has_its_own_part_of_a_texture() {
        for number in 0..13 {
            let (x, y) = place(number);
            assert!(x + SIZE.0 < PAGE && y + SIZE.1 < PAGE);
            for other in 0..number {
                let (a, b) = place(other);
                assert!(x.abs_diff(a) > SIZE.0 || y.abs_diff(b) > SIZE.1);
            }
            assert_eq!(super::number(card(number)), number);
        }
    }

    #[test]
    fn the_corner_is_measured_below_the_suit() {
        let mut picture = RgbImage::from_pixel(SIZE.0, SIZE.1, Rgb([255; 3]));
        assert_eq!(corner_end(&picture), None);
        for (from, to) in [(20, 70), (80, 120), (400, 450)] {
            for y in from..to {
                for x in 20..60 {
                    picture.put_pixel(x, y, Rgb([200, 0, 0]));
                }
            }
        }
        let end = corner_end(&picture).unwrap() * SIZE.1 as f32;
        assert_eq!(end.round(), 120.);
    }

    #[test]
    fn a_set_is_kept_small_and_reads_back() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="134"/>"##;
        let mut noise = 1_u32;
        let mut files = Files::new();
        let mut pictures = BTreeMap::new();
        for number in 0..CARDS {
            files.insert(number, (String::new(), svg.to_vec()));
            pictures.insert(number, RgbImage::new(4, 4));
        }
        files.insert(0, ("photo".into(), b"photo".to_vec()));
        let (name, back) = unpack(&pack("Mine", &files, &pictures).unwrap()).unwrap();
        assert_eq!((name.as_str(), back.len()), ("Mine", CARDS));
        assert_eq!((&*back[&0].0, &*back[&1].0), ("AS.jpg", "2S.svg"));
        assert_eq!(back[&51].1, svg);
        // Drawings that do not pack well are kept as photos instead.
        let mut large = svg.to_vec();
        large.extend((0..MAX_KEPT * 2).map(|_| {
            noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (noise >> 24) as u8
        }));
        files.insert(1, (String::new(), large));
        let (_, back) = unpack(&pack("Mine", &files, &pictures).unwrap()).unwrap();
        assert_eq!(back[&1].0, "2S.jpg");
    }

    #[test]
    fn bad_files_are_refused_with_the_reason() {
        let zip = |name: &str, bytes: &[u8]| zip::write(&[(name.into(), bytes.into())], "");
        let refused = |bytes: &[u8]| NewSet::from_zip(bytes, "x").err().unwrap();
        assert_eq!(refused(b"no"), Error::Zip(zip::Error::NotAZip));
        assert_eq!(refused(&zip("notes.txt", b"hello")), Error::NoCards);
        let unsafe_path = refused(&zip("../AS.svg", b"<svg"));
        assert!(unsafe_path.message().contains("unsafe"));
        let broken = refused(&zip("deck/AS.svg", b"<svg oops"));
        assert_eq!(broken.message(), "AS.svg is damaged. Nothing was added.");
        assert!(refused(&zip("AS.png", b"text"))
            .message()
            .starts_with("AS.png is not"));
    }

    #[test]
    fn sets_are_kept_in_free_places_until_they_are_removed() -> std::io::Result<()> {
        let folder = crate::appearance::TestFolder::new("faces");
        let forget = || STATE.with(|state| state.borrow_mut().names = None);
        let file = |place: u8| folder.0.join(format!("own-faces-{}.zip", place + 1));
        forget();
        assert!(places().is_empty());
        for place in 0..PLACES as u8 {
            assert!(has_room());
            let name = unused_name("Mine");
            let kept = zip::write(&[("AS.svg".into(), vec![place])], &name);
            assert_eq!(store(name, &kept)?, place);
            assert_eq!(stored(place), Some(kept));
        }
        assert!(!has_room());
        assert!(store("More".into(), b"").is_err());
        // The names are read from the files when the game starts again.
        forget();
        assert_eq!(
            [0, 1, 2, 3].map(name),
            ["Mine", "Mine 2", "Mine 3", "Mine 4"]
        );
        remove(1)?;
        remove(1)?;
        assert!(!file(1).exists() && file(2).exists());
        assert_eq!(places(), [0, 2, 3]);
        // A damaged file keeps its place, so that nothing is written over it.
        std::fs::write(file(2), "oops")?;
        forget();
        assert_eq!(name(2), "Damaged cards");
        assert_eq!(store("New".into(), b"new")?, 1);
        assert_eq!(std::fs::read(file(2))?, b"oops");
        forget();
        Ok(())
    }
}
