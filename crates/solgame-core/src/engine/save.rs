//! Generic, versioned save format: a [`DealId`] plus the ordered [`Action`] list
//! of the current timeline, for every game. Replaces per-game opcodes.
//!
//! Layout (all integers little-endian):
//!
//! ```text
//! "SOLGAME-SAVE-3\n"            magic
//! u32 body_len, u32 crc32(body) body is everything after this header
//! body: u16 schema | u8 id_len, id bytes (ASCII, <= 64) | u16 rules_revision
//!       | u8 shuffle_revision | u64 seed | u8 attempt_len, attempt bytes (<= 32) | u64 elapsed_ms
//!       | u32 action_count | actions
//! action: u8 tag, then 1 Move{u16 from, u16 to, u8 count} | 2 Draw
//!       | 3 DealRow | 4 Remove{u16} | 5 Pair{u16, u16} | 6 Fill | 7 Redeal
//!       | 8 CompoundMove{u16 from, u16 to, u8 count}
//!       | 9 ExtractBuried{u16 from, u16 to, u16 index}
//!       | 10 TurnLastReserve{u16}
//!       | 11 RemoveGroup{u8 count, count u16 sorted unique zone IDs}
//! ```
//!
//! The schema version is independent of game rule revisions: a save names the
//! revisions it was recorded under, and loading refuses (rather than guesses)
//! when the registered spec no longer matches them.

use std::fmt;

use super::{
    registry, Action, DealId, Event, Game as _, GameId, GroupSlots, RuleGame, ZoneId,
    MAX_GROUP_SLOTS,
};

pub const MAGIC: &[u8] = b"SOLGAME-SAVE-3\n";
pub const SCHEMA: u16 = 1;
/// Schema 2 extends the schema-1 payload with a final Standard-scoring tag.
/// Saving an unscored deal still emits byte-for-byte schema 1.
const SCORED_SCHEMA: u16 = 2;
const STANDARD_SCORE_TAG: u8 = 1;
/// Far more than any game needs, so that a damaged file cannot ask for much. A
/// win with four decks takes some 500 moves without a detour or a wasted draw.
pub const MAX_ACTIONS: usize = 8192;
const MAX_ID: usize = 64;
pub const MAX_ATTEMPT: usize = 32;
const HEADER: usize = MAGIC.len() + 8;
/// Group tag, count, and up to nine u16 zone IDs.
const MAX_ENCODED_ACTION_BYTES: usize = 2 + 2 * MAX_GROUP_SLOTS;
/// Largest possible file: fixed fields plus every action at its longest.
pub const MAX_FILE: usize = HEADER
    + 2
    + 1
    + MAX_ID
    + 2
    + 1
    + 8
    + 1
    + MAX_ATTEMPT
    + 8
    + 4
    + MAX_ENCODED_ACTION_BYTES * MAX_ACTIONS
    + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveGame {
    pub deal: DealId,
    /// Opaque identity of the attempt, for statistics bookkeeping.
    pub attempt: Vec<u8>,
    pub elapsed_ms: u64,
    /// Whether this classic Klondike attempt is scored; totals are replayed.
    pub standard_score: bool,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    NotASave,
    Truncated,
    Corrupt,
    UnsupportedSchema(u16),
    TooManyActions,
    Malformed(&'static str),
    UnknownGame(GameId),
    /// The game exists but its rules or shuffle changed since the save was made.
    RevisionMismatch(GameId),
    IllegalAction(usize),
    AlreadyFinished,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASave => f.write_str("not a Solgame save file"),
            Self::Truncated => f.write_str("save file is truncated"),
            Self::Corrupt => f.write_str("save file failed its integrity check"),
            Self::UnsupportedSchema(v) => write!(f, "save schema {v} is not supported"),
            Self::TooManyActions => f.write_str("save exceeds the action limit"),
            Self::Malformed(why) => write!(f, "malformed save: {why}"),
            Self::UnknownGame(id) => write!(f, "this build does not know the game {id}"),
            Self::RevisionMismatch(id) => write!(f, "the rules of {id} changed since this save"),
            Self::IllegalAction(i) => write!(f, "action {} of the save is illegal", i + 1),
            Self::AlreadyFinished => f.write_str("the saved deal is already finished"),
        }
    }
}
impl std::error::Error for SaveError {}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

impl SaveGame {
    pub fn new(deal: DealId) -> Self {
        Self {
            deal,
            attempt: Vec::new(),
            elapsed_ms: 0,
            standard_score: false,
            actions: Vec::new(),
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, SaveError> {
        let id = self.deal.game.as_str().as_bytes();
        if id.is_empty() || id.len() > MAX_ID || !id.iter().all(|b| b.is_ascii_graphic()) {
            return Err(SaveError::Malformed("game id"));
        }
        if self.actions.len() > MAX_ACTIONS {
            return Err(SaveError::TooManyActions);
        }
        let mut body = Vec::new();
        Self::check_scoring(self.deal.game.as_str(), self.standard_score)?;
        let schema = if self.standard_score {
            SCORED_SCHEMA
        } else {
            SCHEMA
        };
        body.extend(schema.to_le_bytes());
        body.push(id.len() as u8);
        body.extend(id);
        body.extend(self.deal.rules_revision.to_le_bytes());
        body.push(self.deal.shuffle_revision);
        body.extend(self.deal.seed.to_le_bytes());
        if self.attempt.len() > MAX_ATTEMPT {
            return Err(SaveError::Malformed("attempt id"));
        }
        body.push(self.attempt.len() as u8);
        body.extend(&self.attempt);
        body.extend(self.elapsed_ms.to_le_bytes());
        body.extend((self.actions.len() as u32).to_le_bytes());
        for action in &self.actions {
            match *action {
                Action::Move { from, count, to } => {
                    body.push(1);
                    body.extend(from.0.to_le_bytes());
                    body.extend(to.0.to_le_bytes());
                    body.push(count);
                }
                Action::CompoundMove { from, count, to } => {
                    // New intent only; tag 1 and the underlying deal revision are unchanged.
                    body.push(8);
                    body.extend(from.0.to_le_bytes());
                    body.extend(to.0.to_le_bytes());
                    body.push(count);
                }
                Action::ExtractBuried { from, index, to } => {
                    body.push(9);
                    body.extend(from.0.to_le_bytes());
                    body.extend(to.0.to_le_bytes());
                    body.extend(index.to_le_bytes());
                }
                Action::Draw => body.push(2),
                Action::TurnLastReserve(zone) => {
                    body.push(10);
                    body.extend(zone.0.to_le_bytes());
                }
                Action::TurnUp(zone) => {
                    body.push(12);
                    body.extend(zone.0.to_le_bytes());
                }
                Action::DealRow => body.push(3),
                Action::Fill => body.push(6),
                Action::Redeal => body.push(7),
                Action::Remove(z) => {
                    body.push(4);
                    body.extend(z.0.to_le_bytes());
                }
                Action::RemoveGroup(group) => {
                    body.push(11);
                    body.push(group.as_slice().len() as u8);
                    for zone in group.as_slice() {
                        body.extend(zone.0.to_le_bytes());
                    }
                }
                Action::Pair(a, b) => {
                    body.push(5);
                    body.extend(a.0.to_le_bytes());
                    body.extend(b.0.to_le_bytes());
                }
            }
        }
        if self.standard_score {
            body.push(STANDARD_SCORE_TAG);
        }
        let mut out = Vec::with_capacity(HEADER + body.len());
        out.extend(MAGIC);
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(crc32(&body).to_le_bytes());
        out.extend(body);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, SaveError> {
        if bytes.len() > MAX_FILE {
            return Err(SaveError::Malformed("file too large"));
        }
        if !bytes.starts_with(MAGIC) {
            return Err(SaveError::NotASave);
        }
        let mut head = Reader(&bytes[MAGIC.len()..]);
        let len = head.u32()? as usize;
        let crc = head.u32()?;
        let body = head.0;
        if body.len() < len {
            return Err(SaveError::Truncated);
        }
        if body.len() > len {
            return Err(SaveError::Malformed("trailing bytes"));
        }
        if crc32(body) != crc {
            return Err(SaveError::Corrupt);
        }
        let mut r = Reader(body);
        let schema = r.u16()?;
        if !matches!(schema, SCHEMA | SCORED_SCHEMA) {
            return Err(SaveError::UnsupportedSchema(schema));
        }
        let id_len = r.u8()? as usize;
        if id_len == 0 || id_len > MAX_ID {
            return Err(SaveError::Malformed("game id"));
        }
        let id = r.take(id_len)?;
        if !id.iter().all(|b| b.is_ascii_graphic()) {
            return Err(SaveError::Malformed("game id"));
        }
        let game = GameId::new(String::from_utf8_lossy(id).into_owned());
        let rules_revision = r.u16()?;
        let shuffle_revision = r.u8()?;
        let seed = r.u64()?;
        let attempt_len = r.u8()? as usize;
        if attempt_len > MAX_ATTEMPT {
            return Err(SaveError::Malformed("attempt id"));
        }
        let attempt = r.take(attempt_len)?.to_vec();
        let elapsed_ms = r.u64()?;
        let count = r.u32()? as usize;
        if count > MAX_ACTIONS {
            return Err(SaveError::TooManyActions);
        }
        let mut actions = Vec::with_capacity(count);
        for _ in 0..count {
            actions.push(match r.u8()? {
                1 => {
                    let from = ZoneId(r.u16()?);
                    let to = ZoneId(r.u16()?);
                    Action::Move {
                        from,
                        count: r.u8()?,
                        to,
                    }
                }
                2 => Action::Draw,
                3 => Action::DealRow,
                4 => Action::Remove(ZoneId(r.u16()?)),
                5 => Action::Pair(ZoneId(r.u16()?), ZoneId(r.u16()?)),
                6 => Action::Fill,
                7 => Action::Redeal,
                8 => {
                    let from = ZoneId(r.u16()?);
                    let to = ZoneId(r.u16()?);
                    Action::CompoundMove {
                        from,
                        to,
                        count: r.u8()?,
                    }
                }
                9 => {
                    let from = ZoneId(r.u16()?);
                    let to = ZoneId(r.u16()?);
                    Action::ExtractBuried {
                        from,
                        index: r.u16()?,
                        to,
                    }
                }
                10 => Action::TurnLastReserve(ZoneId(r.u16()?)),
                11 => {
                    let count = usize::from(r.u8()?);
                    if !(2..=MAX_GROUP_SLOTS).contains(&count) {
                        return Err(SaveError::Malformed("invalid group count"));
                    }
                    let mut zones = [ZoneId(0); MAX_GROUP_SLOTS];
                    let selected = &mut zones[..count];
                    for zone in selected.iter_mut() {
                        *zone = ZoneId(r.u16()?);
                    }
                    if selected.windows(2).any(|p| p[0].0 >= p[1].0) {
                        return Err(SaveError::Malformed("noncanonical group slots"));
                    }
                    GroupSlots::new(selected)
                        .map(Action::RemoveGroup)
                        .ok_or(SaveError::Malformed("group slots"))?
                }
                12 => Action::TurnUp(ZoneId(r.u16()?)),
                _ => return Err(SaveError::Malformed("unknown action")),
            });
        }
        let standard_score = schema == SCORED_SCHEMA;
        if standard_score && r.u8()? != STANDARD_SCORE_TAG {
            return Err(SaveError::Malformed("unknown scoring mode"));
        }
        Self::check_scoring(game.as_str(), standard_score)?;
        if !r.0.is_empty() {
            return Err(SaveError::Malformed("trailing bytes"));
        }
        Ok(Self {
            deal: DealId {
                game,
                rules_revision,
                shuffle_revision,
                seed,
            },
            attempt,
            elapsed_ms,
            standard_score,
            actions,
        })
    }

    fn check_scoring(id: &str, standard_score: bool) -> Result<(), SaveError> {
        use crate::scoring::{Mode, Profile};
        if standard_score
            && !Profile::for_game_id(id)
                .is_some_and(|profile| profile.modes().contains(&Mode::Standard))
        {
            return Err(SaveError::Malformed(
                "scoring is not supported for this game",
            ));
        }
        Ok(())
    }

    /// Rebuild the position by replaying every action on the registered spec.
    /// Refuses unknown games, changed revisions, illegal actions, and deals that
    /// are already won (only unfinished attempts are resumable).
    pub fn replay(&self) -> Result<RuleGame, SaveError> {
        self.replay_observed(|_, _| {})
    }

    /// During replay observe successful engine events without mutating the board.
    /// Discard observer results if replay ultimately rejects the save.
    pub fn replay_observed(
        &self,
        mut observe: impl FnMut(&RuleGame, &[Event]),
    ) -> Result<RuleGame, SaveError> {
        Self::check_scoring(self.deal.game.as_str(), self.standard_score)?;
        use super::klondike::{vegas, VEGAS_DRAW1, VEGAS_DRAW3};
        use crate::DrawProfile;

        // Vegas is a dedicated profile, not a catalog variant yet. Its mode
        // is implied by the stable rule ID, never by the Standard score tag.
        let mut game = match self.deal.game.as_str() {
            VEGAS_DRAW1 => RuleGame::new(vegas(DrawProfile::One), self.deal.seed),
            VEGAS_DRAW3 => RuleGame::new(vegas(DrawProfile::Three), self.deal.seed),
            _ => registry::lookup(&self.deal.game)
                .ok_or_else(|| SaveError::UnknownGame(self.deal.game.clone()))?
                .start(self.deal.seed),
        }
        .map_err(|_| SaveError::UnknownGame(self.deal.game.clone()))?;
        if game.deal_id() != self.deal {
            return Err(SaveError::RevisionMismatch(self.deal.game.clone()));
        }
        for (i, &action) in self.actions.iter().enumerate() {
            let events = game
                .apply(action)
                .map_err(|_| SaveError::IllegalAction(i))?;
            if events.contains(&Event::Won) && i + 1 != self.actions.len() {
                return Err(SaveError::IllegalAction(i + 1));
            }
            observe(&game, &events);
        }
        if game.outcome() == super::Outcome::Won {
            return Err(SaveError::AlreadyFinished);
        }
        Ok(game)
    }
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], SaveError> {
        self.0.split_off(..n).ok_or(SaveError::Truncated)
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], SaveError> {
        let (head, rest) = self.0.split_first_chunk().ok_or(SaveError::Truncated)?;
        self.0 = rest;
        Ok(*head)
    }
    fn u8(&mut self) -> Result<u8, SaveError> {
        self.bytes().map(u8::from_le_bytes)
    }
    fn u16(&mut self) -> Result<u16, SaveError> {
        self.bytes().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Result<u32, SaveError> {
        self.bytes().map(u32::from_le_bytes)
    }
    fn u64(&mut self) -> Result<u64, SaveError> {
        self.bytes().map(u64::from_le_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_action_budget_round_trips_move_and_buried_draw_records() {
        let mut actions = vec![
            Action::Move {
                from: ZoneId(0),
                count: 1,
                to: ZoneId(1)
            };
            MAX_ACTIONS - 1
        ];
        actions.push(Action::ExtractBuried {
            from: ZoneId(1),
            index: 0,
            to: ZoneId(18),
        });
        let save = SaveGame {
            deal: DealId {
                game: GameId::new(super::super::fan::THREE_SHUFFLES_AND_A_DRAW),
                rules_revision: 1,
                shuffle_revision: 1,
                seed: 9,
            },
            attempt: vec![0; MAX_ATTEMPT],
            elapsed_ms: 75,
            standard_score: false,
            actions,
        };
        // This is a codec boundary test; the record sequence is not replayed.
        let bytes = save.encode().unwrap();
        assert_eq!(SaveGame::decode(&bytes).unwrap(), save);
    }
    #[test]
    fn nine_slot_group_records_round_trip_to_the_full_action_budget() {
        let group = GroupSlots::new(&[
            ZoneId(8),
            ZoneId(7),
            ZoneId(6),
            ZoneId(5),
            ZoneId(4),
            ZoneId(3),
            ZoneId(2),
            ZoneId(1),
            ZoneId(0),
        ])
        .unwrap();
        assert_eq!(group.as_slice(), &(0..9).map(ZoneId).collect::<Vec<_>>());
        let mut save = SaveGame::new(super::super::pairing_grid::fifteens().deal_id(28126));
        save.actions = vec![Action::RemoveGroup(group); MAX_ACTIONS];
        assert_eq!(SaveGame::decode(&save.encode().unwrap()).unwrap(), save);

        save.actions.truncate(1);
        let source = save.encode().unwrap();
        let start = source.len() - MAX_ENCODED_ACTION_BYTES;
        assert_eq!(source[start], 11);
        assert!(GroupSlots::new(&[ZoneId(2), ZoneId(2)]).is_none());
        for mutation in [0, 1, 2] {
            let mut bad = source.clone();
            match mutation {
                0 => bad[start + 1] = 10,             // oversized count
                1 => bad[start + 4] = bad[start + 2], // duplicate second zone
                2 => bad.swap(start + 2, start + 4),  // noncanonical order
                _ => unreachable!(),
            }
            let checksum = crc32(&bad[HEADER..]).to_le_bytes();
            bad[MAGIC.len() + 4..HEADER].copy_from_slice(&checksum);
            assert!(matches!(
                SaveGame::decode(&bad),
                Err(SaveError::Malformed(_))
            ));
        }
    }
}
