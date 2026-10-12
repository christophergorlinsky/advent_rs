//! MAIN PROGRAM
//!
//! Adventure (rev 2: 20 treasures)
//!
//! History: Original idea & 5-treasure version (adventures) by Willie Crowther
//!          15-treasure version (adventure) by Don Woods, April-June 1977
//!          20-treasure version (rev 2) by Don Woods, August 1978
//!          Errata fixed: 78/12/25
//!          Revived 2017 as Open Adventure.

use std::fs::File;
use std::io::Write;

use advent_rs::actions::action;
use advent_rs::advent::*;
use advent_rs::dungeon::*;
use advent_rs::init::initialise;
use advent_rs::misc::*;
use advent_rs::saveresume::restore;
use advent_rs::score::terminate;

/// Command-line options.
struct Options {
    logfile: Option<File>,
    oldstyle: bool,
    restore_file: Option<File>,
}

fn usage(program: &str) -> ! {
    eprintln!("Usage: {program} [-l logfilename] [-o] [-r restorefilename]");
    eprintln!("        -l create a log file of your game named as specified'");
    eprintln!("        -o 'oldstyle' (no prompt, no command editing, displays 'Initialising...')");
    eprintln!("        -r restore from specified saved game file");
    exit(1)
}

/// Parse options the way getopt(3) would with the option string "l:or:".
fn parse_options() -> Options {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| "advent".into());
    let mut options = Options {
        logfile: None,
        oldstyle: false,
        restore_file: None,
    };

    while let Some(arg) = args.next() {
        if arg == "--" {
            break;
        }
        // Like GNU getopt, skip over non-option arguments.
        let Some(flags) = arg.strip_prefix('-').filter(|f| !f.is_empty()) else {
            continue;
        };
        for (i, flag) in flags.char_indices() {
            match flag {
                'o' => options.oldstyle = true,
                'l' | 'r' => {
                    // The argument is the rest of this word, or the next one.
                    let rest = &flags[i + 1..];
                    let value = if rest.is_empty() {
                        args.next()
                    } else {
                        Some(rest.to_string())
                    };
                    let Some(value) = value else {
                        eprintln!("{program}: option requires an argument -- '{flag}'");
                        usage(&program);
                    };
                    if flag == 'l' {
                        options.logfile = File::create(&value).ok();
                        if options.logfile.is_none() {
                            eprintln!("advent: can't open logfile {value} for write");
                        }
                    } else {
                        options.restore_file = File::open(&value).ok();
                        if options.restore_file.is_none() {
                            eprintln!("advent: can't open save file {value} for read");
                        }
                    }
                    break;
                }
                _ => {
                    eprintln!("{program}: invalid option -- '{flag}'");
                    usage(&program);
                }
            }
        }
    }
    options
}

fn main() {
    let options = parse_options();

    let mut game = Game::new();
    game.settings.logfp = options.logfile;
    if options.oldstyle {
        game.settings.oldstyle = true;
        game.settings.prompt = false;
    }

    // Initialize game variables.
    let seedval = initialise(&mut game);

    match options.restore_file {
        Some(file) => {
            restore(&mut game, file);
        }
        None => {
            game.novice = yes(
                &mut game,
                ARBITRARY_MESSAGES[WELCOME_YOU as usize],
                ARBITRARY_MESSAGES[CAVE_NEARBY as usize],
                ARBITRARY_MESSAGES[NO_MESSAGE as usize],
            );
            if game.novice {
                game.limit = NOVICELIMIT;
            }
        }
    }

    if let Some(logfp) = game.settings.logfp.as_mut() {
        let _ = writeln!(logfp, "seed {seedval}");
    }

    // Interpret commands until EOF or interrupt.
    let mut command = Command::new();
    loop {
        // If we're supposed to move, move.
        if !do_move(&mut game) {
            continue;
        }

        // Get a command.
        if !do_command(&mut game, &mut command) {
            break;
        }
    }
    // Show score and exit.
    terminate(&game, Termination::QuitGame);
}

/// Check if this location is eligible for any hints. If the player has been
/// here long enough, offer one. Ignore "HINTS" < 4 (special stuff, see
/// database notes).
fn checkhints(game: &mut Game) {
    if CONDITIONS[game.loc as usize] < game.conds {
        return;
    }
    for (hint, info) in HINTS.iter().enumerate() {
        if game.hinted[hint] {
            continue;
        }
        if !cndbit(game.loc, hint as i32 + 1 + COND_HBASE) {
            game.hintlc[hint] = -1;
        }
        game.hintlc[hint] += 1;

        // Come here if they've been long enough at the required location(s)
        // for some unused hint.
        if game.hintlc[hint] < info.turns {
            continue;
        }
        match hint {
            0 => {
                // cave
                if !(game.prop[GRATE as usize] == GRATE_CLOSED && !game.here(KEYS)) {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            1 => {
                // bird
                if !(game.place[BIRD as usize] == game.loc
                    && game.toting(ROD)
                    && game.oldobj == BIRD)
                {
                    return;
                }
            }
            2 => {
                // snake
                if !(game.here(SNAKE) && !game.here(BIRD)) {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            3 => {
                // maze
                if !(nothing_here_or_recently(game) && game.holdng > 1) {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            4 => {
                // dark
                if !(game.prop[EMERALD as usize] != STATE_NOTFOUND
                    && game.prop[PYRAMID as usize] == STATE_NOTFOUND)
                {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            5 => {
                // witt
            }
            6 => {
                // urn
                if game.dflag != 0 {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            7 => {
                // woods
                if !nothing_here_or_recently(game) {
                    return;
                }
            }
            8 => {
                // ogre
                let i = atdwrf(game, game.loc);
                if i < 0 {
                    game.hintlc[hint] = 0;
                    return;
                }
                if !(game.here(OGRE) && i == 0) {
                    return;
                }
            }
            9 => {
                // jade
                if !(game.tally == 1 && game.prop[JADE as usize] < 0) {
                    game.hintlc[hint] = 0;
                    return;
                }
            }
            _ => bug(BugType::HintNumberExceedsGotoList),
        }

        // Offer the hint.
        game.hintlc[hint] = 0;
        if !yes(
            game,
            Some(info.question),
            ARBITRARY_MESSAGES[NO_MESSAGE as usize],
            ARBITRARY_MESSAGES[OK_MAN as usize],
        ) {
            return;
        }
        let penalty = info.penalty;
        rspeak_with(game, HINT_COST, &[penalty.into(), penalty.into()]);
        game.hinted[hint] = yes(
            game,
            ARBITRARY_MESSAGES[WANT_HINT as usize],
            Some(info.hint),
            ARBITRARY_MESSAGES[OK_MAN as usize],
        );
        if game.hinted[hint] && game.limit > WARNTIME {
            game.limit += WARNTIME * penalty;
        }
    }
}

/// True if there are no objects here, nor at the last two locations.
fn nothing_here_or_recently(game: &Game) -> bool {
    [game.loc, game.oldloc, game.oldlc2]
        .iter()
        .all(|&loc| game.atloc[loc as usize] == NO_OBJECT)
}

/// True if `treasure` is the pyramid and the player is where it is too
/// easy for the pirate to take it from them.
fn pyramid_protected(game: &Game, treasure: Obj) -> bool {
    treasure == PYRAMID
        && (game.loc == OBJECTS[PYRAMID as usize].plac
            || game.loc == OBJECTS[EMERALD as usize].plac)
}

/// Handle the pirate, if dwarf `i` is the pirate and has spotted the
/// player. Returns true if `i` is the pirate.
fn spotted_by_pirate(game: &mut Game, i: usize) -> bool {
    if i != PIRATE {
        return false;
    }

    // The pirate's spotted the player. The pirate leaves them alone once
    // they've found the chest. `snarfed` counts treasures that are here. If
    // there are none, and tally=1 for an unseen chest, let the pirate be
    // spotted. Note that game.place[CHEST] = LOC_NOWHERE might mean that
    // they've thrown it to the troll, but in that case they've seen the
    // chest (game.prop[CHEST] == STATE_FOUND).
    if game.loc == game.chloc || game.prop[CHEST as usize] != STATE_NOTFOUND {
        return true;
    }
    let mut snarfed = 0;
    let mut movechest = false;
    let mut robplayer = false;
    for treasure in 1..=NOBJECTS {
        // The pirate won't take the pyramid from the plover room or the
        // dark room (too easy!).
        if !OBJECTS[treasure as usize].is_treasure || pyramid_protected(game, treasure) {
            continue;
        }
        if game.toting(treasure) || game.here(treasure) {
            snarfed += 1;
        }
        if game.toting(treasure) {
            movechest = true;
            robplayer = true;
        }
    }
    // Force chest placement before player finds last treasure.
    if game.tally == 1
        && snarfed == 0
        && game.place[CHEST as usize] == LOC_NOWHERE
        && game.here(LAMP)
        && game.prop[LAMP as usize] == LAMP_BRIGHT
    {
        rspeak(game, PIRATE_SPOTTED);
        movechest = true;
    }
    // Do things in this order (chest move before robbery) so the chest is
    // listed last at the maze location.
    if movechest {
        move_object(game, CHEST, game.chloc);
        move_object(game, MESSAG, game.chloc2);
        game.dloc[PIRATE] = game.chloc;
        game.odloc[PIRATE] = game.chloc;
        game.dseen[PIRATE] = false;
    } else {
        // You might get a hint of the pirate's presence even if the chest
        // doesn't move...
        if game.odloc[PIRATE] != game.dloc[PIRATE] && pct(game, 20) {
            rspeak(game, PIRATE_RUSTLES);
        }
    }
    if robplayer {
        rspeak(game, PIRATE_POUNCES);
        for treasure in 1..=NOBJECTS {
            if !OBJECTS[treasure as usize].is_treasure || pyramid_protected(game, treasure) {
                continue;
            }
            if game.at(treasure) && game.fixed[treasure as usize] == IS_FREE {
                carry(game, treasure, game.loc);
            }
            if game.toting(treasure) {
                drop(game, treasure, game.chloc);
            }
        }
    }

    true
}

/// Dwarves move. Return true if the player survives, false if they die.
fn dwarfmove(game: &mut Game) -> bool {
    // Dwarf stuff. See earlier comments for description of variables.
    // Remember sixth dwarf is pirate and is thus very different except for
    // motion rules.

    // First off, don't let the dwarves follow the player into a pit or a
    // wall. Activate the whole mess the first time they get as far as the
    // Hall of Mists (what indeep() tests). If game.newloc is forbidden to
    // the pirate (in particular, if it's beyond the troll bridge), bypass
    // dwarf stuff. That way the pirate can't steal the return toll, and
    // dwarves can't meet the bear. Also means dwarves won't follow the
    // player into a dead end in the maze, but c'est la vie. They'll wait
    // outside the dead end.
    if game.loc == LOC_NOWHERE || forced(game.loc) || cndbit(game.newloc, COND_NOARRR) {
        return true;
    }

    // Dwarf activity level ratchets up.
    if game.dflag == 0 {
        if indeep(game.loc) {
            game.dflag = 1;
        }
        return true;
    }

    // When we encounter the first dwarf, we kill 0, 1, or 2 of the 5
    // dwarves. If any of the survivors is at game.loc, replace them with
    // the alternate.
    if game.dflag == 1 {
        if !indeep(game.loc) || (pct(game, 95) && (!cndbit(game.loc, COND_NOBACK) || pct(game, 85)))
        {
            return true;
        }
        game.dflag = 2;
        for _ in 0..2 {
            let j = 1 + randrange(game, NDWARVES as i32 - 1);
            if pct(game, 50) {
                game.dloc[j as usize] = 0;
            }
        }

        // Alternate initial location for dwarf, in case one of them starts
        // out on top of the adventurer.
        for i in 1..NDWARVES {
            if game.dloc[i] == game.loc {
                game.dloc[i] = DALTLC;
            }
            game.odloc[i] = game.dloc[i];
        }
        rspeak(game, DWARF_RAN);
        drop(game, AXE, game.loc);
        return true;
    }

    // Things are in full swing. Move each dwarf at random, except if they've
    // seen us they stick with us. Dwarves stay deep inside. If wandering at
    // random, they don't back up unless there's no alternative. If they
    // don't have to move, they attack. And, of course, dead dwarves don't do
    // much of anything.
    game.dtotal = 0;
    let mut attack = 0;
    let mut stick = 0;
    for i in 1..=NDWARVES {
        if game.dloc[i] == 0 {
            continue;
        }
        // Fill tk with all the places this dwarf might go (1-based).
        let mut tk = [0 as Loc; 21];
        let mut j = 1;
        let mut kk = TKEY[game.dloc[i] as usize];
        if kk != 0 {
            loop {
                let entry = TRAVEL[kk];
                game.newloc = entry.destval;
                // Have we avoided a dwarf encounter?
                let avoided = entry.desttype != DestType::Goto
                    || !indeep(game.newloc)
                    || game.newloc == game.odloc[i]
                    || (j > 1 && game.newloc == tk[j - 1])
                    // This can't actually happen.
                    || j >= tk.len() - 1
                    || game.newloc == game.dloc[i]
                    || forced(game.newloc)
                    || (i == PIRATE && cndbit(game.newloc, COND_NOARRR))
                    || entry.nodwarves;
                if !avoided {
                    tk[j] = game.newloc;
                    j += 1;
                }
                kk += 1;
                if entry.stop {
                    break;
                }
            }
        }
        tk[j] = game.odloc[i];
        if j >= 2 {
            j -= 1;
        }
        let j = 1 + randrange(game, j as i32) as usize;
        game.odloc[i] = game.dloc[i];
        game.dloc[i] = tk[j];
        game.dseen[i] = (game.dseen[i] && indeep(game.loc))
            || (game.dloc[i] == game.loc || game.odloc[i] == game.loc);
        if !game.dseen[i] {
            continue;
        }
        game.dloc[i] = game.loc;
        if spotted_by_pirate(game, i) {
            continue;
        }
        // This threatening little dwarf is in the room with the player!
        game.dtotal += 1;
        if game.odloc[i] == game.dloc[i] {
            attack += 1;
            if game.knfloc >= 0 {
                game.knfloc = game.loc;
            }
            if randrange(game, 1000) < 95 * (game.dflag - 2) {
                stick += 1;
            }
        }
    }

    // Now we know what's happening. Let's tell the poor sucker about it.
    if game.dtotal == 0 {
        return true;
    }
    let msg = if game.dtotal == 1 {
        DWARF_SINGLE
    } else {
        DWARF_PACK
    };
    rspeak_with(game, msg, &[game.dtotal.into()]);
    if attack == 0 {
        return true;
    }
    if game.dflag == 2 {
        game.dflag = 3;
    }
    if attack > 1 {
        rspeak_with(game, THROWN_KNIVES, &[attack.into()]);
        let msg = match stick {
            0 => NONE_HIT,
            1 => ONE_HIT,
            _ => MULTIPLE_HITS,
        };
        rspeak_with(game, msg, &[stick.into()]);
    } else {
        rspeak(game, KNIFE_THROWN);
        rspeak(game, if stick != 0 { GETS_YOU } else { MISSES_YOU });
    }
    if stick == 0 {
        return true;
    }
    game.oldlc2 = game.loc;
    false
}

/// "You're dead, Jim."
///
/// If the current location is zero, it means the clown got themselves
/// killed. We'll allow this NDEATHS times. Each death results in a message
/// (obituaries[n]) which offers reincarnation; if accepted, this results in
/// the matching yes-response. The last time, if they want another chance,
/// they get a snide remark as we exit. When reincarnated, all objects being
/// carried get dropped at game.oldlc2 (presumably the last place prior to
/// being killed) without change of props. The loop runs backwards to assure
/// that the bird is dropped before the cage. (This kluge could be changed
/// once we're sure all references to bird and cage are done by keywords.)
/// The lamp is a special case (it wouldn't do to leave it in the cave). It
/// is turned off and left outside the building (only if it was being
/// carried, of course). The player is left inside the building (and heaven
/// help them if they try to xyzzy back into the cave without the lamp!).
/// game.oldloc is zapped so they can't just "retreat".
fn croak(game: &mut Game) {
    let obituary = OBITUARIES[game.numdie as usize];

    game.numdie += 1;

    if game.closng {
        // Died during closing time. No resurrection. Tally up a death and
        // exit.
        rspeak(game, DEATH_CLOSING);
        terminate(game, Termination::EndGame);
    } else if !yes(
        game,
        Some(obituary.query),
        Some(obituary.yes_response),
        ARBITRARY_MESSAGES[OK_MAN as usize],
    ) || game.numdie == NDEATHS
    {
        // The player doesn't want to try again, or has used all of their
        // lives.
        terminate(game, Termination::EndGame);
    } else {
        // Empty the liquids in the player's inventory, turn off the lamp,
        // and drop all items where they died.
        game.place[WATER as usize] = LOC_NOWHERE;
        game.place[OIL as usize] = LOC_NOWHERE;
        if game.toting(LAMP) {
            game.prop[LAMP as usize] = LAMP_DARK;
        }
        for obj in (1..=NOBJECTS).rev() {
            if game.toting(obj) {
                // Always leave the lamp where it's accessible aboveground.
                let where_ = if obj == LAMP { LOC_START } else { game.oldlc2 };
                drop(game, obj, where_);
            }
        }
        game.loc = LOC_BUILDING;
        game.oldloc = LOC_BUILDING;
        game.newloc = LOC_BUILDING;
    }
}

/// Describe the location to the user.
fn describe_location(game: &mut Game) {
    let description = LOCATIONS[game.loc as usize].description;
    let mut msg = description.small;

    if game.abbrev[game.loc as usize] % game.abbnum == 0 || msg.is_none() {
        msg = description.big;
    }

    if !forced(game.loc) && game.dark() {
        msg = ARBITRARY_MESSAGES[PITCH_DARK as usize];
    }

    if game.toting(BEAR) {
        rspeak(game, TAME_BEAR);
    }

    speak(game, msg);

    if game.loc == LOC_Y2 && pct(game, 25) && !game.closng {
        rspeak(game, SAYS_PLUGH);
    }
}

/// Are two travel entries equal for purposes of skip after failed
/// condition?
fn traveleq(a: usize, b: usize) -> bool {
    let (a, b) = (&TRAVEL[a], &TRAVEL[b]);
    a.condtype == b.condtype
        && a.condarg1 == b.condarg1
        && a.condarg2 == b.condarg2
        && a.desttype == b.desttype
        && a.destval == b.destval
}

/// Skip past the travel entries that are equivalent to `entry`.
fn skip_equivalent_entries(entry: usize) -> usize {
    let mut next = entry;
    loop {
        if TRAVEL[next].stop {
            bug(BugType::ConditionalTravelEntryWithNoAlteration);
        }
        next += 1;
        if !traveleq(entry, next) {
            return next;
        }
    }
}

/// Given the current location in game.loc, and a motion verb number in
/// `motion`, put the new location in game.newloc. The current location is
/// saved in game.oldloc in case the player wants to retreat. The current
/// game.oldloc is saved in game.oldlc2, in case they die. (If they do,
/// game.newloc will be limbo, and game.oldloc will be what killed them, so
/// we need game.oldlc2, which is the last place they were safe.)
fn playermove(game: &mut Game, mut motion: Vocab) {
    let mut travel_entry = TKEY[game.loc as usize];
    game.newloc = game.loc;
    if travel_entry == 0 {
        bug(BugType::LocationHasNoTravelEntries);
    }
    if motion == NUL {
        return;
    } else if motion == BACK {
        // Handle "go back". Look for a verb which goes from game.loc to
        // game.oldloc, or to game.oldlc2 if game.oldloc has forced motion.
        // te_tmp saves entry -> forced loc -> previous loc.
        motion = game.oldloc;
        if forced(motion) {
            motion = game.oldlc2;
        }
        game.oldlc2 = game.oldloc;
        game.oldloc = game.loc;
        if cndbit(game.loc, COND_NOBACK) {
            rspeak(game, TWIST_TURN);
            return;
        }
        if motion == game.loc {
            rspeak(game, FORGOT_PATH);
            return;
        }

        let mut te_tmp = 0;
        loop {
            let entry = TRAVEL[travel_entry];
            let scratchloc = entry.destval;
            if entry.desttype != DestType::Goto || scratchloc != motion {
                if entry.desttype == DestType::Goto
                    && forced(scratchloc)
                    && TRAVEL[TKEY[scratchloc as usize]].destval == motion
                {
                    te_tmp = travel_entry;
                }
                if !entry.stop {
                    // Go to the next travel entry for this location.
                    travel_entry += 1;
                    continue;
                }
                // We've reached the end of travel entries for game.loc.
                travel_entry = te_tmp;
                if travel_entry == 0 {
                    rspeak(game, NOT_CONNECTED);
                    return;
                }
            }

            motion = TRAVEL[travel_entry].motion;
            travel_entry = TKEY[game.loc as usize];
            break; // fall through to ordinary travel
        }
    } else if motion == LOOK {
        // Look. Can't give more detail. Pretend it wasn't dark (though it
        // may now be dark) so the player won't fall into a pit while staring
        // into the gloom.
        if game.detail < 3 {
            rspeak(game, NO_MORE_DETAIL);
        }
        game.detail += 1;
        game.wzdark = false;
        game.abbrev[game.loc as usize] = 0;
        return;
    } else if motion == CAVE {
        // Cave. Different messages depending on whether above ground.
        let msg = if outside(game.loc) && game.loc != LOC_GRATE {
            FOLLOW_STREAM
        } else {
            NEED_DETAIL
        };
        rspeak(game, msg);
        return;
    } else {
        // None of the specials.
        game.oldlc2 = game.oldloc;
        game.oldloc = game.loc;
    }

    // Look for a way to fulfil the motion verb passed in; travel_entry
    // indexes the beginning of the motion entries for here (game.loc).
    loop {
        let entry = &TRAVEL[travel_entry];
        if entry.terminates() || entry.motion == motion {
            break;
        }
        if entry.stop {
            // Couldn't find an entry matching the motion word passed in.
            // Various messages depending on word given.
            let msg = match motion {
                EAST | WEST | SOUTH | NORTH | NE | NW | SW | SE | UP | DOWN => BAD_DIRECTION,
                FORWARD | LEFT | RIGHT => UNSURE_FACING,
                OUTSIDE | INSIDE => NO_INOUT_HERE,
                XYZZY | PLUGH => NOTHING_HAPPENS,
                CRAWL => WHICH_WAY,
                _ => CANT_APPLY,
            };
            rspeak(game, msg);
            return;
        }
        travel_entry += 1;
    }

    // (ESR) We've found a destination that goes with the motion verb. Next
    // we need to check any conditional(s) on this destination, and possibly
    // on following entries.
    loop {
        // Skip entries whose conditions fail.
        loop {
            let entry = TRAVEL[travel_entry];
            let (condarg1, condarg2) = (entry.condarg1, entry.condarg2);
            let satisfied = match entry.condtype {
                // YAML N and [pct N] conditionals.
                CondType::Goto | CondType::Pct => condarg1 == 0 || pct(game, condarg1),
                // YAML [with OBJ] clause.
                CondType::Carry | CondType::With => {
                    game.toting(condarg1) || (entry.condtype == CondType::With && game.at(condarg1))
                }
                // YAML [not OBJ STATE] clause.
                CondType::Not => game.prop[condarg1 as usize] != condarg2,
            };
            if satisfied {
                break;
            }
            // We arrive here on conditional failure. Skip to the next
            // non-matching destination.
            travel_entry = skip_equivalent_entries(travel_entry);
        }

        // Found an eligible rule, now execute it.
        let entry = TRAVEL[travel_entry];
        game.newloc = entry.destval;
        match entry.desttype {
            DestType::Goto => return,
            DestType::Speak => {
                // Execute a speak rule.
                rspeak(game, game.newloc);
                game.newloc = game.loc;
                return;
            }
            DestType::Special => match game.newloc {
                1 => {
                    // Special travel 1. Plover-alcove passage. Can carry only
                    // the emerald. Note: the travel table must include
                    // "useless" entries going through the passage, which can
                    // never be used for actual motion, but can be spotted by
                    // "go back".
                    game.newloc = if game.loc == LOC_PLOVER {
                        LOC_ALCOVE
                    } else {
                        LOC_PLOVER
                    };
                    if game.holdng > 1 || (game.holdng == 1 && !game.toting(EMERALD)) {
                        game.newloc = game.loc;
                        rspeak(game, MUST_DROP);
                    }
                    return;
                }
                2 => {
                    // Special travel 2. Plover transport. Drop the emerald
                    // (only use special travel if toting it), so the player
                    // is forced to use the plover-passage to get it out.
                    // Having dropped it, go back and pretend they weren't
                    // carrying it after all.
                    drop(game, EMERALD, game.loc);
                    travel_entry = skip_equivalent_entries(travel_entry);
                    continue;
                }
                3 => {
                    // Special travel 3. Troll bridge. Must be done only as
                    // special motion so that dwarves won't wander across and
                    // encounter the bear. (They won't follow the player
                    // there because that region is forbidden to the pirate.)
                    // If game.prop[TROLL] == TROLL_PAIDONCE, the player has
                    // crossed since paying, so step out and block them.
                    // (Standard travel entries check for
                    // game.prop[TROLL] == TROLL_UNPAID.) Special stuff for
                    // the bear.
                    let troll = &OBJECTS[TROLL as usize];
                    if game.prop[TROLL as usize] == TROLL_PAIDONCE {
                        pspeak(game, TROLL, SpeakType::Look, true, TROLL_PAIDONCE);
                        game.prop[TROLL as usize] = TROLL_UNPAID;
                        destroy(game, TROLL2);
                        move_object(game, TROLL2 + NOBJECTS, IS_FREE);
                        move_object(game, TROLL, troll.plac);
                        move_object(game, TROLL + NOBJECTS, troll.fixd);
                        juggle(game, CHASM);
                        game.newloc = game.loc;
                    } else {
                        game.newloc = troll.plac + troll.fixd - game.loc;
                        if game.prop[TROLL as usize] == TROLL_UNPAID {
                            game.prop[TROLL as usize] = TROLL_PAIDONCE;
                        }
                        if !game.toting(BEAR) {
                            return;
                        }
                        state_change(game, CHASM, BRIDGE_WRECKED);
                        game.prop[TROLL as usize] = TROLL_GONE;
                        drop(game, BEAR, game.newloc);
                        game.fixed[BEAR as usize] = IS_FIXED;
                        game.prop[BEAR as usize] = BEAR_DEAD;
                        game.oldlc2 = game.newloc;
                        croak(game);
                    }
                    return;
                }
                _ => bug(BugType::SpecialTravel500GtLGt300ExceedsGotoList),
            },
        }
    }
}

/// Check game limit and lamp timers.
fn lampcheck(game: &mut Game) {
    if game.prop[LAMP as usize] == LAMP_BRIGHT {
        game.limit -= 1;
    }

    // Another way we can force an end to things is by having the lamp give
    // out. When it gets close, we come here to warn the player. The first
    // arm checks if the lamp and fresh batteries are here, in which case we
    // replace the batteries and continue. The second is for other cases of
    // the lamp dying. Even after it goes out, the player can explore outside
    // for a while if desired.
    if game.limit <= WARNTIME {
        if game.here(BATTERY) && game.prop[BATTERY as usize] == FRESH_BATTERIES && game.here(LAMP) {
            rspeak(game, REPLACE_BATTERIES);
            game.prop[BATTERY as usize] = DEAD_BATTERIES;
            game.limit += BATTERYLIFE;
            game.lmwarn = false;
        } else if !game.lmwarn && game.here(LAMP) {
            game.lmwarn = true;
            let msg = if game.prop[BATTERY as usize] == DEAD_BATTERIES {
                MISSING_BATTERIES
            } else if game.place[BATTERY as usize] == LOC_NOWHERE {
                LAMP_DIM
            } else {
                GET_BATTERIES
            };
            rspeak(game, msg);
        }
    }
    if game.limit == 0 {
        game.limit = -1;
        game.prop[LAMP as usize] = LAMP_DARK;
        if game.here(LAMP) {
            rspeak(game, LAMP_OUT);
        }
    }
}

/// Handle the closing of the cave. The cave closes "clock1" turns after
/// the last treasure has been located (including the pirate's chest, which
/// may of course never show up). Note that the treasures need not have been
/// taken yet, just located. Hence clock1 must be large enough to get out of
/// the cave (it only ticks while inside the cave). When it hits zero, we
/// start closing the cave, and then sit back and wait for the player to try
/// to get out. If they don't within clock2 turns, we close the cave; if they
/// do try, we assume they panic, and give them a few additional turns to get
/// frantic before we close. When clock2 hits zero, we transport them into
/// the final puzzle. Note that the puzzle depends upon all sorts of random
/// things. For instance, there must be no water or oil, since there are
/// beanstalks which we don't want to be able to water, since the code can't
/// handle it. Also, we can have no keys, since there is a grate (having
/// moved the fixed object!) there separating the player from all the
/// treasures. Most of these problems arise from the use of negative prop
/// numbers to suppress the object descriptions until the player has
/// actually moved the objects.
///
/// Returns true if the cave is closed.
fn closecheck(game: &mut Game) -> bool {
    // If a turn threshold has been met, apply penalties and tell the player
    // about it.
    for threshold in TURN_THRESHOLDS.iter() {
        if game.turns == threshold.threshold + 1 {
            game.trnluz += threshold.point_loss;
            speak(game, Some(threshold.message));
        }
    }

    // Don't tick game.clock1 unless well into cave (and not at Y2).
    if game.tally == 0 && indeep(game.loc) && game.loc != LOC_Y2 {
        game.clock1 -= 1;
    }

    // When the first warning comes, we lock the grate, destroy the bridge,
    // kill all the dwarves (and the pirate), remove the troll and bear
    // (unless dead), and set "closng" to true. Leave the dragon; too much
    // trouble to move it. From now until clock2 runs out, the player cannot
    // unlock the grate, move to any location outside the cave, or create
    // the bridge. Nor can they be resurrected if they die. Note that the
    // snake is already gone, since they got to the treasure accessible only
    // via the hall of the mountain king. Also, they've been in the giant
    // room (to get eggs), so we can refer to it. Also also, they've gotten
    // the pearl, so we know the bivalve is an oyster. *And*, the dwarves
    // must have been activated, since we've found the chest.
    if game.clock1 == 0 {
        game.prop[GRATE as usize] = GRATE_CLOSED;
        game.prop[FISSURE as usize] = UNBRIDGED;
        for i in 1..=NDWARVES {
            game.dseen[i] = false;
            game.dloc[i] = LOC_NOWHERE;
        }
        let troll = &OBJECTS[TROLL as usize];
        destroy(game, TROLL);
        move_object(game, TROLL + NOBJECTS, IS_FREE);
        move_object(game, TROLL2, troll.plac);
        move_object(game, TROLL2 + NOBJECTS, troll.fixd);
        juggle(game, CHASM);
        if game.prop[BEAR as usize] != BEAR_DEAD {
            destroy(game, BEAR);
        }
        game.prop[CHAIN as usize] = CHAIN_HEAP;
        game.fixed[CHAIN as usize] = IS_FREE;
        game.prop[AXE as usize] = AXE_HERE;
        game.fixed[AXE as usize] = IS_FREE;
        rspeak(game, CAVE_CLOSING);
        game.clock1 = -1;
        game.closng = true;
        return game.closed;
    } else if game.clock1 < 0 {
        game.clock2 -= 1;
    }
    if game.clock2 == 0 {
        // Once the player has panicked, and clock2 has run out, we come here
        // to set up the storage room. The room has two locations, hardwired
        // as LOC_NE and LOC_SW. At the ne end, we place empty bottles, a
        // nursery of plants, a bed of oysters, a pile of lamps, rods with
        // stars, sleeping dwarves, and the player. At the sw end we place a
        // grate over treasures, snake pit, covey of caged birds, more rods,
        // and pillows. A mirror stretches across one wall. Many of the
        // objects come from known locations and/or states (e.g. the snake
        // is known to have been destroyed and needn't be carried away from
        // its old "place"), making the various objects be handled
        // differently. We also drop all other objects the player might be
        // carrying (lest they have some which could cause trouble, such as
        // the keys). We describe the flash of light and trundle back.
        let stash = |game: &mut Game, obj: Obj, loc: Loc, pval: i32| {
            game.prop[obj as usize] = put(game, obj, loc, pval);
        };
        stash(game, BOTTLE, LOC_NE, EMPTY_BOTTLE);
        stash(game, PLANT, LOC_NE, PLANT_THIRSTY);
        stash(game, OYSTER, LOC_NE, STATE_FOUND);
        stash(game, LAMP, LOC_NE, LAMP_DARK);
        stash(game, ROD, LOC_NE, STATE_FOUND);
        stash(game, DWARF, LOC_NE, 0);
        game.loc = LOC_NE;
        game.oldloc = LOC_NE;
        game.newloc = LOC_NE;
        // Leave the grate with normal (non-negative) property. Reuse sign.
        put(game, GRATE, LOC_SW, 0);
        put(game, SIGN, LOC_SW, 0);
        game.prop[SIGN as usize] = ENDGAME_SIGN;
        stash(game, SNAKE, LOC_SW, SNAKE_CHASED);
        stash(game, BIRD, LOC_SW, BIRD_CAGED);
        stash(game, CAGE, LOC_SW, STATE_FOUND);
        stash(game, ROD2, LOC_SW, STATE_FOUND);
        stash(game, PILLOW, LOC_SW, STATE_FOUND);

        stash(game, MIRROR, LOC_NE, STATE_FOUND);
        game.fixed[MIRROR as usize] = LOC_SW;

        for obj in 1..=NOBJECTS {
            if game.toting(obj) {
                destroy(game, obj);
            }
        }

        rspeak(game, CAVE_CLOSED);
        game.closed = true;
        return game.closed;
    }

    lampcheck(game);
    false
}

/// Print out descriptions of objects at this location. If not closing and
/// property value is negative, tally off another treasure. The rug is a
/// special case; once seen, its game.prop is RUG_DRAGON (dragon on it) till
/// the dragon is killed. Similarly for the chain; game.prop is initially
/// CHAINING_BEAR (locked to bear). These hacks are because game.prop=0 is
/// needed to get full score.
fn listobjects(game: &mut Game) {
    if game.dark() {
        return;
    }
    game.abbrev[game.loc as usize] += 1;
    let mut i = game.atloc[game.loc as usize];
    while i != 0 {
        let next = game.link[i as usize];
        let obj = if i > NOBJECTS { i - NOBJECTS } else { i };
        i = next;

        if obj == STEPS && game.toting(NUGGET) {
            continue;
        }
        if game.prop[obj as usize] < 0 {
            if game.closed {
                continue;
            }
            game.prop[obj as usize] = STATE_FOUND;
            if obj == RUG {
                game.prop[RUG as usize] = RUG_DRAGON;
            }
            if obj == CHAIN {
                game.prop[CHAIN as usize] = CHAINING_BEAR;
            }
            game.tally -= 1;
            // Note: There used to be a test here to see whether the player
            // had blown it so badly that they could never ever see the
            // remaining treasures, and if so the lamp was zapped to 35
            // turns. But the tests were too simple-minded; things like
            // killing the bird before the snake was gone (can never see
            // jewelry), and doing it "right" was hopeless. E.G., could cross
            // troll bridge several times, using up all available treasures,
            // breaking vase, using coins to buy batteries, etc., and
            // eventually never be able to get across again. If bottle were
            // left on far side, could then never get eggs or trident, and
            // the effects propagate. So the whole thing was flushed. Anyone
            // who makes such a gross blunder isn't likely to find everything
            // else anyway (so goes the rationalisation).
        }
        let state = if obj == STEPS {
            if game.loc == game.fixed[STEPS as usize] {
                STEPS_UP
            } else {
                STEPS_DOWN
            }
        } else {
            game.prop[obj as usize]
        };
        pspeak(game, obj, SpeakType::Look, true, state);
    }
}

/// Pre-process a command to tease out a few specific cases:
/// - "enter water" or "enter stream": weird specific case that gets the
///   user wet, and then kicks us back to get another command
/// - `<object> <verb>`: irregular form of input, but should be allowed. We
///   switch back to `<verb> <object>` form for further processing.
/// - "grate": if in a location with a grate, we move to that grate. If
///   we're in a number of other places, we move to the entrance.
/// - "water plant", "oil plant", "water door", "oil door": change to "pour
///   water" or "pour oil" based on context
/// - "cage bird": if the bird is present, we change to "carry bird"
///
/// Returns true if pre-processing is complete, and we're ready to move to
/// the primary command processing, false otherwise.
fn preprocess_command(game: &mut Game, command: &mut Command) -> bool {
    if command.word[0].kind == WordType::Motion
        && command.word[0].id == ENTER
        && (command.word[1].id == STREAM || command.word[1].id == WATER)
    {
        let msg = if liqloc(game.loc) == WATER {
            FEET_WET
        } else {
            WHERE_QUERY
        };
        rspeak(game, msg);
        return false;
    }

    if command.word[0].kind == WordType::Object {
        // From OV to VO form.
        if command.word[1].kind == WordType::Action {
            command.word.swap(0, 1);
        }

        if command.word[0].id == GRATE {
            command.word[0].kind = WordType::Motion;
            if [LOC_START, LOC_VALLEY, LOC_SLIT].contains(&game.loc) {
                command.word[0].id = DEPRESSION;
            }
            if [LOC_COBBLE, LOC_DEBRIS, LOC_AWKWARD, LOC_BIRD, LOC_PITTOP].contains(&game.loc) {
                command.word[0].id = ENTRANCE;
            }
        }
        if (command.word[0].id == WATER || command.word[0].id == OIL)
            && (command.word[1].id == PLANT || command.word[1].id == DOOR)
            && game.at(command.word[1].id)
        {
            command.word[1] = command.word[0].clone();
            command.word[0].id = POUR;
            command.word[0].kind = WordType::Action;
            command.word[0].raw = "pour".to_string();
        }
        if command.word[0].id == CAGE
            && command.word[1].id == BIRD
            && game.here(CAGE)
            && game.here(BIRD)
        {
            command.word[0].id = CARRY;
            command.word[0].kind = WordType::Action;
        }
    }

    // If no word type is given for the first word, we assume it's a motion.
    if command.word[0].kind == WordType::NoWordType {
        command.word[0].kind = WordType::Motion;
    }

    command.state = CommandState::Preprocessed;
    true
}

/// Actually execute the move to the new location and dwarf movement.
fn do_move(game: &mut Game) -> bool {
    // Can't leave cave once it's closing (except by main office).
    if outside(game.newloc) && game.newloc != 0 && game.closng {
        rspeak(game, EXIT_CLOSED);
        game.newloc = game.loc;
        if !game.panic {
            game.clock2 = PANICTIME;
        }
        game.panic = true;
    }

    // See if a dwarf has seen the player and has come from where they want
    // to go. If so, the dwarf's blocking the way. If coming from a place
    // forbidden to the pirate (dwarves rooted in place) let them get out
    // (and attacked).
    if game.newloc != game.loc && !forced(game.loc) && !cndbit(game.loc, COND_NOARRR) {
        let blocked = (1..NDWARVES).any(|i| game.odloc[i] == game.newloc && game.dseen[i]);
        if blocked {
            game.newloc = game.loc;
            rspeak(game, DWARF_BLOCK);
        }
    }
    game.loc = game.newloc;

    if !dwarfmove(game) {
        croak(game);
    }

    if game.loc == LOC_NOWHERE {
        croak(game);
    }

    // The easiest way to get killed is to fall into a pit in pitch
    // darkness.
    if !forced(game.loc) && game.dark() && game.wzdark && pct(game, 35) {
        rspeak(game, PIT_FALL);
        game.oldlc2 = game.loc;
        croak(game);
        return false;
    }

    true
}

/// Get and execute a command. Returns false at end of input.
fn do_command(game: &mut Game, command: &mut Command) -> bool {
    clear_command(game, command);

    // Describe the current location and (maybe) get the next command.
    while command.state != CommandState::Executed {
        describe_location(game);

        if forced(game.loc) {
            playermove(game, HERE);
            return true;
        }

        listobjects(game);

        // Command not yet given; keep getting commands from the user until
        // a valid command is both given and executed.
        clear_command(game, command);
        while command.state <= CommandState::Given {
            if game.closed {
                // If closing time, check for any objects being toted with
                // game.prop < 0 and stash them. This way objects won't be
                // described until they've been picked up and put down
                // separate from their respective piles.
                if game.prop[OYSTER as usize] < 0 && game.toting(OYSTER) {
                    pspeak(game, OYSTER, SpeakType::Look, true, 1);
                }
                for obj in 1..=NOBJECTS {
                    if game.toting(obj) && game.prop[obj as usize] < 0 {
                        game.prop[obj as usize] = game.stashed(obj);
                    }
                }
            }

            // Check to see if the room is dark. If the knife is here, and
            // it's dark, the knife permanently disappears.
            game.wzdark = game.dark();
            if game.knfloc != LOC_NOWHERE && game.knfloc != game.loc {
                game.knfloc = LOC_NOWHERE;
            }

            // Check for hints, get input from the user, increment the turn,
            // and pre-process commands. Keep going until pre-processing is
            // done.
            while command.state < CommandState::Preprocessed {
                checkhints(game);

                // Get command input from the user.
                if !get_command_input(game, command) {
                    return false;
                }

                game.turns += 1;
                preprocess_command(game, command);
            }

            // Check if the game is closed, and exit if it is.
            if closecheck(game) {
                return true;
            }

            // Loop until all words in the command are processed.
            while command.state == CommandState::Preprocessed {
                command.state = CommandState::Processing;

                if command.word[0].id == WORD_NOT_FOUND {
                    // Gee, I don't understand.
                    sspeak(DONT_KNOW, &command.word[0].raw);
                    clear_command(game, command);
                    continue;
                }

                // Give the user hints of shortcuts.
                if command.word[0].raw.eq_ignore_ascii_case("west") {
                    game.iwest += 1;
                    if game.iwest == 10 {
                        rspeak(game, W_IS_WEST);
                    }
                }
                if command.word[0].raw.eq_ignore_ascii_case("go")
                    && command.word[1].id != WORD_EMPTY
                {
                    game.igo += 1;
                    if game.igo == 10 {
                        rspeak(game, GO_UNNEEDED);
                    }
                }

                match command.word[0].kind {
                    WordType::Motion => {
                        playermove(game, command.word[0].id);
                        command.state = CommandState::Executed;
                        continue;
                    }
                    WordType::Object => {
                        command.part = SpeechPart::Unknown;
                        command.obj = command.word[0].id;
                    }
                    WordType::Action => {
                        command.part = if command.word[1].kind == WordType::Numeric {
                            SpeechPart::Transitive
                        } else {
                            SpeechPart::Intransitive
                        };
                        command.verb = command.word[0].id;
                    }
                    WordType::Numeric => {
                        if !game.settings.oldstyle {
                            sspeak(DONT_KNOW, &command.word[0].raw);
                            clear_command(game, command);
                            continue;
                        }
                    }
                    WordType::NoWordType => bug(BugType::VocabularyTypeNOver1000NotBetween0And3),
                }

                match action(game, command) {
                    PhaseCode::Terminate => command.state = CommandState::Executed,
                    PhaseCode::Move => {
                        playermove(game, NUL);
                        command.state = CommandState::Executed;
                    }
                    PhaseCode::Word2 => {
                        // Get the second word for analysis.
                        command.word[0] = std::mem::take(&mut command.word[1]);
                        command.state = CommandState::Preprocessed;
                    }
                    PhaseCode::Unknown => {
                        // Random intransitive verbs come here. Clear obj
                        // just in case (see attack()).
                        if let Some(first) = command.word[0].raw.get_mut(0..1) {
                            first.make_ascii_uppercase();
                        }
                        sspeak(DO_WHAT, &command.word[0].raw);
                        command.obj = NO_OBJECT;

                        // Object cleared; we need to go back to the
                        // preprocessing step.
                        command.state = CommandState::Given;
                    }
                    PhaseCode::CheckHint => command.state = CommandState::Given,
                    PhaseCode::DwarfWake => {
                        // Oh dear, they've disturbed the dwarves.
                        rspeak(game, DWARVES_AWAKEN);
                        terminate(game, Termination::EndGame);
                    }
                    PhaseCode::ClearObj => clear_command(game, command),
                    PhaseCode::Top => {}
                }
            }
        }
    }

    // Command completely executed; we return true.
    true
}
