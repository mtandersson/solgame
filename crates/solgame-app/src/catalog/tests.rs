use super::*;

mod filters;
mod freecell_profiles;
mod klondike_profiles;
mod launch;
mod navigation;
mod play_status;
mod remembered;
mod rules;
mod search;
mod spider_profiles;
mod yukon_profiles;

fn golf() -> Variant {
    Variant::from_favorite_key("golf-non-wrapping").unwrap()
}
