//! Initialisation.

use std::time::{SystemTime, UNIX_EPOCH};

use super::advent::*;
use super::dungeon::*;
use super::misc::{drop, print_line, set_seed};

/// Set up a new game: seed the random number generator from the clock, place
/// every object, and count the treasures. Returns the seed used.
pub fn initialise(game: &mut Game) -> i32 {
    if game.settings.oldstyle {
        print_line("Initialising...");
    }

    let seedval = clock_seed();
    set_seed(game, seedval);

    game.place[1..].fill(LOC_NOWHERE);

    // Set up the game.atloc and game.link arrays. drop() prefixes new
    // objects onto the lists, and we want things in the other order, so run
    // the loop backwards. If an object is in two locations, drop it twice.
    // Two-placed objects are typically best described last, so drop them
    // first.
    for obj in (1..=NOBJECTS).rev() {
        let object = &OBJECTS[obj as usize];
        if object.fixd > 0 {
            drop(game, obj + NOBJECTS, object.fixd);
            drop(game, obj, object.plac);
        }
    }

    for obj in (1..=NOBJECTS).rev() {
        let object = &OBJECTS[obj as usize];
        game.fixed[obj as usize] = object.fixd;
        if object.plac != 0 && object.fixd <= 0 {
            drop(game, obj, object.plac);
        }
    }

    // Treasure props are initially STATE_NOTFOUND, and are set to
    // STATE_FOUND the first time they are described. game.tally keeps track
    // of how many are not yet found, so we know when to close the cave.
    for (treasure, object) in OBJECTS.iter().enumerate().skip(1) {
        if object.is_treasure {
            if object.inventory.is_some() {
                game.prop[treasure] = STATE_NOTFOUND;
            }
            game.tally -= game.prop[treasure];
        }
    }

    // The lowest hint bit: any location with a hint has a cond at least
    // this large.
    game.conds = 1 << (COND_HBASE + 1);

    seedval
}

/// A seed that differs from run to run, in the range of C's `rand()`.
fn clock_seed() -> i32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    (nanos % i32::MAX as u128) as i32
}
