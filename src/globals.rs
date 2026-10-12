//! TRANSITIONAL: the C globals, still used directly by modules that have not
//! been converted yet. Converted code takes the game state by reference
//! instead. This module is deleted once `main.rs` owns the state.

use super::advent::{Game, Settings};

pub static mut game: Game = Game::new();
pub static mut settings: Settings = Settings::new();
