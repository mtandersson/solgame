//! What the file of a game needs.

pub(crate) use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, FocusPolicy, Grid, RuleText, Strip,
};
pub(crate) use crate::engine::ZoneRole::{
    Cell, Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste,
};
pub(crate) use crate::engine::*;
pub(crate) use crate::{Card, DrawProfile, KlondikeLayout, Rank, Suit};
pub(crate) use std::sync::Arc;
