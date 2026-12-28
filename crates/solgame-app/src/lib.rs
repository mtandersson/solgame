//! Local Solgame application services.
pub mod announcer;
pub mod audio;
#[doc(hidden)]
pub mod auto_pacing;
pub mod backup;
pub mod board;
#[cfg(any(feature = "window", feature = "tui-graphics"))]
pub mod card_art;
#[cfg(any(feature = "window", feature = "tui-graphics"))]
pub mod card_scene;
pub mod card_spacing;
pub mod clock;
pub mod clock_board;
pub mod crescent;
mod desktop;
pub mod dial;
pub mod feedback;
pub mod files;
#[doc(hidden)]
pub mod freecell_motion;
pub mod gallery_board;
pub mod generic_board;
pub mod generic_table;
pub mod geometry;
pub mod history;
pub mod host;
mod large_board;
pub mod own_rules;
pub mod placed_board;
pub mod platform;
pub mod pyramid_board;
pub mod resume;
pub mod spec_game;
pub mod stock_display;
#[doc(hidden)]
pub mod table_motion;
