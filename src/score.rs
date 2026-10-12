//! Scoring and wrap-up.

use super::advent::*;
use super::dungeon::*;
use super::misc::{rspeak, rspeak_with, speak};

/// A score and the maximum possible score it is out of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub points: i32,
    pub max: i32,
}

/// Compute the score. `mode` is `ScoreGame` if scoring (which also reports
/// the score), `QuitGame` if quitting, and `EndGame` if died or won.
///
/// The present scoring algorithm is as follows:
///
/// | Objective                | Points          | Present total possible |
/// |--------------------------|-----------------|-----------------------:|
/// | Getting well into cave   | 25              | 25                     |
/// | Each treasure < chest    | 12              | 60                     |
/// | Treasure chest itself    | 14              | 14                     |
/// | Each treasure > chest    | 16              | 224                    |
/// | Surviving                | (MAX-NUM)*10    | 30                     |
/// | Not quitting             | 4               | 4                      |
/// | Reaching "game.closng"   | 25              | 25                     |
/// | "Closed": Quit/Killed    | 10              |                        |
/// |           Klutzed        | 25              |                        |
/// |           Wrong way      | 30              |                        |
/// |           Success        | 45              | 45                     |
/// | Came to Witt's End       | 1               | 1                      |
/// | Round out the total      | 2               | 2                      |
/// | **Total**                |                 | 430                    |
///
/// Points can also be deducted for using hints or too many turns, or for
/// saving intermediate positions.
pub fn score(game: &Game, mode: Termination) -> Score {
    let mut points = 0;
    let mut max = 0;

    // First tally up the treasures. Must be in building and not broken.
    // Give the poor guy 2 points just for finding each treasure.
    for (i, object) in OBJECTS.iter().enumerate().skip(1) {
        if !object.is_treasure || object.inventory.is_none() {
            continue;
        }
        let worth = match (i as Obj).cmp(&CHEST) {
            std::cmp::Ordering::Less => 12,
            std::cmp::Ordering::Equal => 14,
            std::cmp::Ordering::Greater => 16,
        };
        if game.prop[i] > STATE_NOTFOUND {
            points += 2;
        }
        if game.place[i] == LOC_BUILDING && game.prop[i] == STATE_FOUND {
            points += worth - 2;
        }
        max += worth;
    }

    // Now look at how they finished and how far they got. NDEATHS and
    // game.numdie tell us how well they survived. game.dflag tells us if
    // they ever got suitably deep into the cave. game.closng still indicates
    // whether they reached the endgame. And if they got as far as "cave
    // closed" (indicated by game.closed), then the bonus depends on how.
    points += (NDEATHS - game.numdie) * 10;
    max += NDEATHS * 10;
    if mode == Termination::EndGame {
        points += 4;
    }
    max += 4;
    if game.dflag != 0 {
        points += 25;
    }
    max += 25;
    if game.closng {
        points += 25;
    }
    max += 25;
    if game.closed {
        points += match game.bonus {
            ScoreBonus::None => 10,
            ScoreBonus::Splatter => 25,
            ScoreBonus::Defeat => 30,
            ScoreBonus::Victory => 45,
        };
    }
    max += 45;

    // Did they come to Witt's End as they should?
    if game.place[MAGAZINE as usize] == LOC_WITTSEND {
        points += 1;
    }
    max += 1;

    // Round it off.
    points += 2;
    max += 2;

    // Deduct for hints/turns/saves. Hints < 4 are special; see database desc.
    for (hint, &hinted) in HINTS.iter().zip(&game.hinted) {
        if hinted {
            points -= hint.penalty;
        }
    }
    if game.novice {
        points -= 5;
    }
    if game.clshnt {
        points -= 10;
    }
    points -= game.trnluz + game.saved;

    // Report it if that's what the player asked for.
    if mode == Termination::ScoreGame {
        rspeak_with(
            game,
            GARNERED_POINTS,
            &[
                points.into(),
                max.into(),
                game.turns.into(),
                game.turns.into(),
            ],
        );
    }

    Score { points, max }
}

/// End of game. Let's tell them all about it.
pub fn terminate(game: &Game, mode: Termination) -> ! {
    let Score { points, max } = score(game, mode);

    if points + game.trnluz + 1 >= max && game.trnluz != 0 {
        rspeak(game, TOOK_LONG);
    }
    if points + game.saved + 1 >= max && game.saved != 0 {
        rspeak(game, WITHOUT_SUSPENDS);
    }
    rspeak_with(
        game,
        TOTAL_SCORE,
        &[
            points.into(),
            max.into(),
            game.turns.into(),
            game.turns.into(),
        ],
    );

    let rank = CLASSES[1..=NCLASSES]
        .iter()
        .find(|class| class.threshold >= points);
    match rank {
        Some(class) => {
            speak(game, class.message);
            let to_go = class.threshold + 1 - points;
            rspeak_with(game, NEXT_HIGHER, &[to_go.into(), to_go.into()]);
        }
        None => {
            rspeak(game, OFF_SCALE);
            rspeak(game, NO_HIGHER);
        }
    }
    exit(0)
}
