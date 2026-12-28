/// What a joker shows in its corners and on the strip of it that a column leaves.
pub(crate) const JOKER: &str = "Joker";

pub(crate) fn rank_label(rank: u8) -> &'static str {
    match rank {
        1 => "A",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "9",
        10 => "10",
        11 => "J",
        12 => "Q",
        13 => "K",
        _ => JOKER,
    }
}
