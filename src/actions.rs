//! Actions for the dungeon-running code.

use super::advent::*;
use super::dungeon::*;
use super::misc::*;
use super::saveresume::{resume, suspend};
use super::score::{score, terminate};

/// Print the default message for `verb`.
fn speak_action(game: &Game, verb: Verb) {
    speak(game, ACTIONS[verb as usize].message);
}

/// Attack. Assume target if unambiguous. "Throw" also links here.
/// Attackable objects fall into two categories: enemies (snake, dwarf,
/// etc.) and others (bird, clam, machine). Ambiguous if 2 enemies, or no
/// enemies but 2 others.
fn attack(game: &mut Game, command: &Command) -> PhaseCode {
    let verb = command.verb;
    let mut obj = command.obj;

    if obj == INTRANSITIVE {
        let mut changes = 0;
        let mut target = |candidate: Obj, present: bool| {
            if present {
                obj = candidate;
                changes += 1;
            }
        };
        target(DWARF, atdwrf(game, game.loc) > 0);
        target(SNAKE, game.here(SNAKE));
        target(
            DRAGON,
            game.at(DRAGON) && game.prop[DRAGON as usize] == DRAGON_BARS,
        );
        target(TROLL, game.at(TROLL));
        target(OGRE, game.at(OGRE));
        target(
            BEAR,
            game.here(BEAR) && game.prop[BEAR as usize] == UNTAMED_BEAR,
        );
        // Check for low-priority targets.
        if obj == INTRANSITIVE {
            let mut target = |candidate: Obj, present: bool| {
                if present {
                    obj = candidate;
                    changes += 1;
                }
            };
            // Can't attack bird or machine by throwing axe.
            target(BIRD, game.here(BIRD) && verb != THROW);
            target(VEND, game.here(VEND) && verb != THROW);
            // Clam and oyster both treated as clam for intransitive case;
            // no harm done.
            target(CLAM, game.here(CLAM) || game.here(OYSTER));
        }
        if changes >= 2 {
            return PhaseCode::Unknown;
        }
    }

    if obj == BIRD {
        if game.closed {
            rspeak(game, UNHAPPY_BIRD);
        } else {
            destroy(game, BIRD);
            rspeak(game, BIRD_DEAD);
        }
        return PhaseCode::ClearObj;
    }
    if obj == VEND {
        let state = if game.prop[VEND as usize] == VEND_BLOCKS {
            VEND_UNBLOCKS
        } else {
            VEND_BLOCKS
        };
        state_change(game, VEND, state);
        return PhaseCode::ClearObj;
    }

    if obj == BEAR {
        match game.prop[BEAR as usize] {
            UNTAMED_BEAR => rspeak(game, BEAR_HANDS),
            SITTING_BEAR | CONTENTED_BEAR => rspeak(game, BEAR_CONFUSED),
            BEAR_DEAD => rspeak(game, ALREADY_DEAD),
            _ => {}
        }
        return PhaseCode::ClearObj;
    }
    if obj == DRAGON && game.prop[DRAGON as usize] == DRAGON_BARS {
        // Fun stuff for dragon. If the player insists on attacking it, win!
        // Set game.prop to dead, move dragon to central location (still
        // fixed), move rug there (not fixed), and move the player there,
        // too. Then do a null motion to get new description.
        rspeak(game, BARE_HANDS_QUERY);
        if !silent_yes(game) {
            speak(game, ARBITRARY_MESSAGES[NASTY_DRAGON as usize]);
            return PhaseCode::Move;
        }
        state_change(game, DRAGON, DRAGON_DEAD);
        game.prop[RUG as usize] = RUG_FLOOR;
        // Hardcoding LOC_SECRET5 as the dragon's death location is ugly.
        // The way it was computed before was worse; it depended on the two
        // dragon locations being LOC_SECRET4 and LOC_SECRET6 and LOC_SECRET5
        // being right between them.
        move_object(game, DRAGON + NOBJECTS, IS_FIXED);
        move_object(game, RUG + NOBJECTS, IS_FREE);
        move_object(game, DRAGON, LOC_SECRET5);
        move_object(game, RUG, LOC_SECRET5);
        drop(game, BLOOD, LOC_SECRET5);
        let dragon = &OBJECTS[DRAGON as usize];
        for i in 1..=NOBJECTS {
            if game.place[i as usize] == dragon.plac || game.place[i as usize] == dragon.fixd {
                move_object(game, i, LOC_SECRET5);
            }
        }
        game.loc = LOC_SECRET5;
        return PhaseCode::Move;
    }

    if obj == OGRE {
        rspeak(game, OGRE_DODGE);
        if atdwrf(game, game.loc) == 0 {
            return PhaseCode::ClearObj;
        }

        rspeak(game, KNIFE_THROWN);
        destroy(game, OGRE);
        let mut dwarves = 0;
        for i in 1..PIRATE {
            if game.dloc[i] == game.loc {
                dwarves += 1;
                game.dloc[i] = LOC_LONGWEST;
                game.dseen[i] = false;
            }
        }
        rspeak(
            game,
            if dwarves > 1 {
                OGRE_PANIC1
            } else {
                OGRE_PANIC2
            },
        );
        return PhaseCode::ClearObj;
    }

    match obj {
        INTRANSITIVE => rspeak(game, NO_TARGET),
        CLAM | OYSTER => rspeak(game, SHELL_IMPERVIOUS),
        SNAKE => rspeak(game, SNAKE_WARNING),
        DWARF => {
            if game.closed {
                return PhaseCode::DwarfWake;
            }
            rspeak(game, BARE_HANDS_QUERY);
        }
        DRAGON => rspeak(game, ALREADY_DEAD),
        TROLL => rspeak(game, ROCKY_TROLL),
        _ => speak_action(game, verb),
    }
    PhaseCode::ClearObj
}

/// FEE FIE FOE FOO (AND FUM). Advance to the next state if given in proper
/// order. Look up foo in the special section of vocab to determine which
/// word we've got. The last word zips the eggs back to the giant room
/// (unless already there).
fn bigwords(game: &mut Game, id: Vocab) -> PhaseCode {
    let in_order = (game.foobar == WORD_EMPTY && id == FEE)
        || (game.foobar == FEE && id == FIE)
        || (game.foobar == FIE && id == FOE)
        || (game.foobar == FOE && id == FOO)
        || (game.foobar == FOE && id == FUM);
    if !in_order {
        if game.loc == LOC_GIANTROOM {
            rspeak(game, START_OVER);
        } else {
            // This is new behavior in Open Adventure - sounds better when
            // the player isn't in the Giant Room.
            rspeak(game, WELL_POINTLESS);
        }
        game.foobar = WORD_EMPTY;
        return PhaseCode::ClearObj;
    }

    game.foobar = id;
    if id != FOO && id != FUM {
        rspeak(game, OK_MAN);
        return PhaseCode::ClearObj;
    }
    game.foobar = WORD_EMPTY;
    let eggs_home = OBJECTS[EGGS as usize].plac;
    if game.place[EGGS as usize] == eggs_home || (game.toting(EGGS) && game.loc == eggs_home) {
        rspeak(game, NOTHING_HAPPENS);
        return PhaseCode::ClearObj;
    }
    // Bring back the troll if we steal the eggs back from him before
    // crossing.
    if game.place[EGGS as usize] == LOC_NOWHERE
        && game.place[TROLL as usize] == LOC_NOWHERE
        && game.prop[TROLL as usize] == TROLL_UNPAID
    {
        game.prop[TROLL as usize] = TROLL_PAIDONCE;
    }
    let state = if game.here(EGGS) {
        EGGS_VANISHED
    } else if game.loc == eggs_home {
        EGGS_HERE
    } else {
        EGGS_DONE
    };
    pspeak(game, EGGS, SpeakType::Look, true, state);
    move_object(game, EGGS, eggs_home);
    PhaseCode::ClearObj
}

/// Blast. No effect unless you've got dynamite, which is a neat trick!
fn blast(game: &mut Game) {
    if game.prop[ROD2 as usize] == STATE_NOTFOUND || !game.closed {
        rspeak(game, REQUIRES_DYNAMITE);
        return;
    }
    let (bonus, msg) = if game.here(ROD2) {
        (ScoreBonus::Splatter, SPLATTER_MESSAGE)
    } else if game.loc == LOC_NE {
        (ScoreBonus::Defeat, DEFEAT_MESSAGE)
    } else {
        (ScoreBonus::Victory, VICTORY_MESSAGE)
    };
    game.bonus = bonus;
    rspeak(game, msg);
    terminate(game, Termination::EndGame);
}

/// Break. Only works for mirror in repository and, of course, the vase.
fn vbreak(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    match obj {
        MIRROR if game.closed => {
            state_change(game, MIRROR, MIRROR_BROKEN);
            return PhaseCode::DwarfWake;
        }
        MIRROR => rspeak(game, TOO_FAR),
        VASE if game.prop[VASE as usize] == VASE_WHOLE => {
            if game.toting(VASE) {
                drop(game, VASE, game.loc);
            }
            state_change(game, VASE, VASE_BROKEN);
            game.fixed[VASE as usize] = IS_FIXED;
        }
        _ => speak_action(game, verb),
    }
    PhaseCode::ClearObj
}

/// Brief. Intransitive only. Suppress full descriptions after first time.
fn brief(game: &mut Game) -> PhaseCode {
    game.abbnum = 10000;
    game.detail = 3;
    rspeak(game, BRIEF_CONFIRM);
    PhaseCode::ClearObj
}

/// Carry an object. Special cases for bird and cage (if bird in cage, can't
/// take one without the other). Liquids also special, since they depend on
/// status of bottle. Also various side effects, etc.
fn vcarry(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE {
        // Carry, no object given yet. OK if only one object present.
        let first = game.atloc[game.loc as usize];
        if first == NO_OBJECT || game.link[first as usize] != 0 || atdwrf(game, game.loc) > 0 {
            return PhaseCode::Unknown;
        }
        obj = first;
    }

    if game.toting(obj) {
        speak_action(game, verb);
        return PhaseCode::ClearObj;
    }

    if obj == MESSAG {
        rspeak(game, REMOVE_MESSAGE);
        destroy(game, MESSAG);
        return PhaseCode::ClearObj;
    }

    if game.fixed[obj as usize] != IS_FREE {
        let msg = match obj {
            // The guard tests whether the plant is tiny or stashed.
            PLANT if game.prop[PLANT as usize] <= PLANT_THIRSTY => DEEP_ROOTS,
            BEAR if game.prop[BEAR as usize] == SITTING_BEAR => BEAR_CHAINED,
            CHAIN if game.prop[BEAR as usize] != UNTAMED_BEAR => STILL_LOCKED,
            RUG if game.prop[RUG as usize] == RUG_HOVER => RUG_HOVERS,
            URN => URN_NOBUDGE,
            CAVITY => DOUGHNUT_HOLES,
            BLOOD => FEW_DROPS,
            SIGN => HAND_PASSTHROUGH,
            _ => YOU_JOKING,
        };
        rspeak(game, msg);
        return PhaseCode::ClearObj;
    }

    if obj == WATER || obj == OIL {
        if !game.here(BOTTLE) || game.liquid() != obj {
            if !game.toting(BOTTLE) {
                rspeak(game, NO_CONTAINER);
                return PhaseCode::ClearObj;
            }
            if game.prop[BOTTLE as usize] == EMPTY_BOTTLE {
                return fill(game, verb, BOTTLE);
            }
            rspeak(game, BOTTLE_FULL);
            return PhaseCode::ClearObj;
        }
        obj = BOTTLE;
    }

    if game.holdng >= INVLIMIT {
        rspeak(game, CARRY_LIMIT);
        return PhaseCode::ClearObj;
    }

    if obj == BIRD && game.prop[BIRD as usize] != BIRD_CAGED && game.stashed(BIRD) != BIRD_CAGED {
        if game.prop[BIRD as usize] == BIRD_FOREST_UNCAGED {
            destroy(game, BIRD);
            rspeak(game, BIRD_CRAP);
            return PhaseCode::ClearObj;
        }
        if !game.toting(CAGE) {
            rspeak(game, CANNOT_CARRY);
            return PhaseCode::ClearObj;
        }
        if game.toting(ROD) {
            rspeak(game, BIRD_EVADES);
            return PhaseCode::ClearObj;
        }
        game.prop[BIRD as usize] = BIRD_CAGED;
    }
    if (obj == BIRD || obj == CAGE)
        && (game.prop[BIRD as usize] == BIRD_CAGED || game.stashed(BIRD) == BIRD_CAGED)
    {
        // The expression maps BIRD to CAGE and CAGE to BIRD.
        carry(game, BIRD + CAGE - obj, game.loc);
    }

    carry(game, obj, game.loc);

    if obj == BOTTLE && game.liquid() != NO_OBJECT {
        let liquid = game.liquid();
        game.place[liquid as usize] = CARRIED;
    }

    if gstone(obj) && game.prop[obj as usize] != STATE_FOUND {
        game.prop[obj as usize] = STATE_FOUND;
        game.prop[CAVITY as usize] = CAVITY_EMPTY;
    }
    rspeak(game, OK_MAN);
    PhaseCode::ClearObj
}

/// Do something to the bear's chain.
fn chain(game: &mut Game, verb: Verb) -> PhaseCode {
    if verb != LOCK {
        if game.prop[BEAR as usize] == UNTAMED_BEAR {
            rspeak(game, BEAR_BLOCKS);
            return PhaseCode::ClearObj;
        }
        if game.prop[CHAIN as usize] == CHAIN_HEAP {
            rspeak(game, ALREADY_UNLOCKED);
            return PhaseCode::ClearObj;
        }
        game.prop[CHAIN as usize] = CHAIN_HEAP;
        game.fixed[CHAIN as usize] = IS_FREE;
        if game.prop[BEAR as usize] != BEAR_DEAD {
            game.prop[BEAR as usize] = CONTENTED_BEAR;
        }

        game.fixed[BEAR as usize] = if game.prop[BEAR as usize] == BEAR_DEAD {
            // Can't be reached until the bear can die in some way other than
            // a bridge collapse. Left in in case this changes.
            IS_FIXED
        } else {
            IS_FREE
        };
        rspeak(game, CHAIN_UNLOCKED);
        return PhaseCode::ClearObj;
    }

    if game.prop[CHAIN as usize] != CHAIN_HEAP {
        rspeak(game, ALREADY_LOCKED);
        return PhaseCode::ClearObj;
    }
    if game.loc != OBJECTS[CHAIN as usize].plac {
        rspeak(game, NO_LOCKSITE);
        return PhaseCode::ClearObj;
    }

    game.prop[CHAIN as usize] = CHAIN_FIXED;

    if game.toting(CHAIN) {
        drop(game, CHAIN, game.loc);
    }
    game.fixed[CHAIN as usize] = IS_FIXED;

    rspeak(game, CHAIN_LOCKED);
    PhaseCode::ClearObj
}

/// Discard object. "Throw" also comes here for most objects. Special cases
/// for bird (might attack snake or dragon) and cage (might contain bird) and
/// vase. Drop coins at vending machine for extra batteries.
fn discard(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == ROD && !game.toting(ROD) && game.toting(ROD2) {
        obj = ROD2;
    }

    if !game.toting(obj) {
        speak_action(game, verb);
        return PhaseCode::ClearObj;
    }

    if gstone(obj) && game.at(CAVITY) && game.prop[CAVITY as usize] != CAVITY_FULL {
        rspeak(game, GEM_FITS);
        game.prop[obj as usize] = STATE_IN_CAVITY;
        game.prop[CAVITY as usize] = CAVITY_FULL;
        let rug_hovers = game.prop[RUG as usize] == RUG_HOVER;
        if game.here(RUG) && ((obj == EMERALD && !rug_hovers) || (obj == RUBY && rug_hovers)) {
            if obj == RUBY {
                rspeak(game, RUG_SETTLES);
            } else if game.toting(RUG) {
                rspeak(game, RUG_WIGGLES);
            } else {
                rspeak(game, RUG_RISES);
            }
            if !game.toting(RUG) || obj == RUBY {
                let state = if rug_hovers { RUG_FLOOR } else { RUG_HOVER };
                game.prop[RUG as usize] = state;
                let where_ = if state == RUG_HOVER {
                    OBJECTS[SAPPH as usize].plac
                } else {
                    state
                };
                move_object(game, RUG + NOBJECTS, where_);
            }
        }
        drop(game, obj, game.loc);
        return PhaseCode::ClearObj;
    }

    if obj == COINS && game.here(VEND) {
        destroy(game, COINS);
        drop(game, BATTERY, game.loc);
        pspeak(game, BATTERY, SpeakType::Look, true, FRESH_BATTERIES);
        return PhaseCode::ClearObj;
    }

    if game.liquid() == obj {
        obj = BOTTLE;
    }
    if obj == BOTTLE && game.liquid() != NO_OBJECT {
        let liquid = game.liquid();
        game.place[liquid as usize] = LOC_NOWHERE;
    }

    if obj == BEAR && game.at(TROLL) {
        let troll = &OBJECTS[TROLL as usize];
        state_change(game, TROLL, TROLL_GONE);
        move_object(game, TROLL, LOC_NOWHERE);
        move_object(game, TROLL + NOBJECTS, IS_FREE);
        move_object(game, TROLL2, troll.plac);
        move_object(game, TROLL2 + NOBJECTS, troll.fixd);
        juggle(game, CHASM);
        drop(game, obj, game.loc);
        return PhaseCode::ClearObj;
    }

    if obj == VASE && game.loc != OBJECTS[PILLOW as usize].plac {
        let state = if game.at(PILLOW) {
            VASE_WHOLE
        } else {
            VASE_DROPPED
        };
        state_change(game, VASE, state);
        if game.prop[VASE as usize] != VASE_WHOLE {
            game.fixed[VASE as usize] = IS_FIXED;
        }
        drop(game, obj, game.loc);
        return PhaseCode::ClearObj;
    }

    if obj == CAGE && game.prop[BIRD as usize] == BIRD_CAGED {
        drop(game, BIRD, game.loc);
    }

    if obj == BIRD {
        if game.at(DRAGON) && game.prop[DRAGON as usize] == DRAGON_BARS {
            rspeak(game, BIRD_BURNT);
            destroy(game, BIRD);
            return PhaseCode::ClearObj;
        }
        if game.here(SNAKE) {
            rspeak(game, BIRD_ATTACKS);
            if game.closed {
                return PhaseCode::DwarfWake;
            }
            destroy(game, SNAKE);
            // Set game.prop for use by travel options.
            game.prop[SNAKE as usize] = SNAKE_CHASED;
        } else {
            rspeak(game, OK_MAN);
        }

        game.prop[BIRD as usize] = if forest(game.loc) {
            BIRD_FOREST_UNCAGED
        } else {
            BIRD_UNCAGED
        };
        drop(game, obj, game.loc);
        return PhaseCode::ClearObj;
    }

    rspeak(game, OK_MAN);
    drop(game, obj, game.loc);
    PhaseCode::ClearObj
}

/// Drink. If no object, assume water and look for it here. If water is in
/// the bottle, drink that, else must be at a water location, so drink
/// stream.
fn drink(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE
        && liqloc(game.loc) != WATER
        && (game.liquid() != WATER || !game.here(BOTTLE))
    {
        return PhaseCode::Unknown;
    }

    if obj == BLOOD {
        destroy(game, BLOOD);
        state_change(game, DRAGON, DRAGON_BLOODLESS);
        game.blooded = true;
        return PhaseCode::ClearObj;
    }

    if obj != INTRANSITIVE && obj != WATER {
        rspeak(game, RIDICULOUS_ATTEMPT);
        return PhaseCode::ClearObj;
    }
    if game.liquid() == WATER && game.here(BOTTLE) {
        game.place[WATER as usize] = LOC_NOWHERE;
        state_change(game, BOTTLE, EMPTY_BOTTLE);
        return PhaseCode::ClearObj;
    }

    speak_action(game, verb);
    PhaseCode::ClearObj
}

/// Eat. Intransitive: assume food if present, else ask what. Transitive:
/// food ok, some things lose appetite, rest are ridiculous.
fn eat(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    match obj {
        INTRANSITIVE | FOOD => {
            if obj == INTRANSITIVE && !game.here(FOOD) {
                return PhaseCode::Unknown;
            }
            destroy(game, FOOD);
            rspeak(game, THANKS_DELICIOUS);
        }
        BIRD | SNAKE | CLAM | OYSTER | DWARF | DRAGON | TROLL | BEAR | OGRE => {
            rspeak(game, LOST_APPETITE)
        }
        _ => speak_action(game, verb),
    }
    PhaseCode::ClearObj
}

/// Extinguish. Lamp, urn, dragon/volcano (nice try).
fn extinguish(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE {
        if game.here(LAMP) && game.prop[LAMP as usize] == LAMP_BRIGHT {
            obj = LAMP;
        }
        if game.here(URN) && game.prop[URN as usize] == URN_LIT {
            obj = URN;
        }
        if obj == INTRANSITIVE {
            return PhaseCode::Unknown;
        }
    }

    match obj {
        URN => {
            if game.prop[URN as usize] != URN_EMPTY {
                state_change(game, URN, URN_DARK);
            } else {
                pspeak(game, URN, SpeakType::Change, true, URN_DARK);
            }
        }
        LAMP => {
            state_change(game, LAMP, LAMP_DARK);
            rspeak(game, if game.dark() { PITCH_DARK } else { NO_MESSAGE });
        }
        DRAGON | VOLCANO => rspeak(game, BEYOND_POWER),
        _ => speak_action(game, verb),
    }
    PhaseCode::ClearObj
}

/// Feed. If bird, no seed. Snake, dragon, troll: quip. If dwarf, make them
/// mad. Bear, special.
fn feed(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    match obj {
        BIRD => rspeak(game, BIRD_PINING),
        DRAGON => {
            if game.prop[DRAGON as usize] != DRAGON_BARS {
                rspeak(game, RIDICULOUS_ATTEMPT);
            } else {
                rspeak(game, NOTHING_EDIBLE);
            }
        }
        SNAKE => {
            if !game.closed && game.here(BIRD) {
                destroy(game, BIRD);
                rspeak(game, BIRD_DEVOURED);
            } else {
                rspeak(game, NOTHING_EDIBLE);
            }
        }
        TROLL => rspeak(game, TROLL_VICES),
        DWARF => {
            if game.here(FOOD) {
                game.dflag += 2;
                rspeak(game, REALLY_MAD);
            } else {
                speak_action(game, verb);
            }
        }
        BEAR => match game.prop[BEAR as usize] {
            BEAR_DEAD => rspeak(game, RIDICULOUS_ATTEMPT),
            UNTAMED_BEAR => {
                if game.here(FOOD) {
                    destroy(game, FOOD);
                    game.fixed[AXE as usize] = IS_FREE;
                    game.prop[AXE as usize] = AXE_HERE;
                    state_change(game, BEAR, SITTING_BEAR);
                } else {
                    rspeak(game, NOTHING_EDIBLE);
                }
            }
            _ => speak_action(game, verb),
        },
        OGRE => {
            if game.here(FOOD) {
                rspeak(game, OGRE_FULL);
            } else {
                speak_action(game, verb);
            }
        }
        _ => rspeak(game, AM_GAME),
    }
    PhaseCode::ClearObj
}

/// Fill. Bottle or urn must be empty, and liquid available. (Vase is
/// nasty.)
fn fill(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if obj == VASE {
        if liqloc(game.loc) == NO_OBJECT {
            rspeak(game, FILL_INVALID);
            return PhaseCode::ClearObj;
        }
        if !game.toting(VASE) {
            rspeak(game, ARENT_CARRYING);
            return PhaseCode::ClearObj;
        }
        rspeak(game, SHATTER_VASE);
        game.prop[VASE as usize] = VASE_BROKEN;
        game.fixed[VASE as usize] = IS_FIXED;
        drop(game, VASE, game.loc);
        return PhaseCode::ClearObj;
    }

    if obj == URN {
        if game.prop[URN as usize] != URN_EMPTY {
            rspeak(game, FULL_URN);
            return PhaseCode::ClearObj;
        }
        if !game.here(BOTTLE) {
            rspeak(game, FILL_INVALID);
            return PhaseCode::ClearObj;
        }
        let liquid = game.liquid();
        match liquid {
            WATER => {
                game.prop[BOTTLE as usize] = EMPTY_BOTTLE;
                rspeak(game, WATER_URN);
            }
            OIL => {
                game.prop[URN as usize] = URN_DARK;
                game.prop[BOTTLE as usize] = EMPTY_BOTTLE;
                rspeak(game, OIL_URN);
            }
            _ => {
                rspeak(game, FILL_INVALID);
                return PhaseCode::ClearObj;
            }
        }
        game.place[liquid as usize] = LOC_NOWHERE;
        return PhaseCode::ClearObj;
    }
    if obj != INTRANSITIVE && obj != BOTTLE {
        speak_action(game, verb);
        return PhaseCode::ClearObj;
    }
    if obj == INTRANSITIVE && !game.here(BOTTLE) {
        return PhaseCode::Unknown;
    }

    if game.here(URN) && game.prop[URN as usize] != URN_EMPTY {
        rspeak(game, URN_NOPOUR);
        return PhaseCode::ClearObj;
    }
    if game.liquid() != NO_OBJECT {
        rspeak(game, BOTTLE_FULL);
        return PhaseCode::ClearObj;
    }
    if liqloc(game.loc) == NO_OBJECT {
        rspeak(game, NO_LIQUID);
        return PhaseCode::ClearObj;
    }

    let state = if liqloc(game.loc) == OIL {
        OIL_BOTTLE
    } else {
        WATER_BOTTLE
    };
    state_change(game, BOTTLE, state);
    if game.toting(BOTTLE) {
        let liquid = game.liquid();
        game.place[liquid as usize] = CARRIED;
    }
    PhaseCode::ClearObj
}

/// Find. Might be carrying it, or it might be here. Else give caveat.
fn find(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if game.toting(obj) {
        rspeak(game, ALREADY_CARRYING);
        return PhaseCode::ClearObj;
    }

    if game.closed {
        rspeak(game, NEEDED_NEARBY);
        return PhaseCode::ClearObj;
    }

    if game.at(obj)
        || (game.liquid() == obj && game.at(BOTTLE))
        || obj == liqloc(game.loc)
        || (obj == DWARF && atdwrf(game, game.loc) > 0)
    {
        rspeak(game, YOU_HAVEIT);
        return PhaseCode::ClearObj;
    }

    speak_action(game, verb);
    PhaseCode::ClearObj
}

/// Fly. Snide remarks unless hovering rug is here.
fn fly(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE {
        if !game.here(RUG) {
            rspeak(game, FLAP_ARMS);
            return PhaseCode::ClearObj;
        }
        if game.prop[RUG as usize] != RUG_HOVER {
            rspeak(game, RUG_NOTHING2);
            return PhaseCode::ClearObj;
        }
        obj = RUG;
    }

    if obj != RUG {
        speak_action(game, verb);
        return PhaseCode::ClearObj;
    }
    if game.prop[RUG as usize] != RUG_HOVER {
        rspeak(game, RUG_NOTHING1);
        return PhaseCode::ClearObj;
    }
    game.oldlc2 = game.oldloc;
    game.oldloc = game.loc;

    if game.prop[SAPPH as usize] == STATE_NOTFOUND {
        game.newloc = game.place[SAPPH as usize];
        rspeak(game, RUG_GOES);
    } else {
        game.newloc = LOC_CLIFF;
        rspeak(game, RUG_RETURNS);
    }
    PhaseCode::Terminate
}

/// Inventory. If object, treat same as find. Else report on current burden.
fn inven(game: &mut Game) -> PhaseCode {
    let mut empty = true;
    for obj in 1..=NOBJECTS {
        if obj == BEAR || !game.toting(obj) {
            continue;
        }
        if empty {
            rspeak(game, NOW_HOLDING);
            empty = false;
        }
        pspeak(game, obj, SpeakType::Touch, false, -1);
    }
    if game.toting(BEAR) {
        rspeak(game, TAME_BEAR);
    }
    if empty {
        rspeak(game, NO_CARRY);
    }
    PhaseCode::ClearObj
}

/// Light. Applicable only to lamp and urn.
fn light(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE {
        let mut selects = 0;
        if game.here(LAMP) && game.prop[LAMP as usize] == LAMP_DARK && game.limit >= 0 {
            obj = LAMP;
            selects += 1;
        }
        if game.here(URN) && game.prop[URN as usize] == URN_DARK {
            obj = URN;
            selects += 1;
        }
        if selects != 1 {
            return PhaseCode::Unknown;
        }
    }

    match obj {
        URN => {
            let state = if game.prop[URN as usize] == URN_EMPTY {
                URN_EMPTY
            } else {
                URN_LIT
            };
            state_change(game, URN, state);
        }
        LAMP => {
            if game.limit < 0 {
                rspeak(game, LAMP_OUT);
            } else {
                state_change(game, LAMP, LAMP_BRIGHT);
                if game.wzdark {
                    return PhaseCode::Top;
                }
            }
        }
        _ => speak_action(game, verb),
    }
    PhaseCode::ClearObj
}

/// Listen. Intransitive only. Print stuff based on object sound properties.
fn listen(game: &mut Game) -> PhaseCode {
    let location = &LOCATIONS[game.loc as usize];
    if location.sound != SILENT {
        rspeak(game, location.sound);
        if !location.loud {
            rspeak(game, NO_MESSAGE);
        }
        return PhaseCode::ClearObj;
    }
    for obj in 1..=NOBJECTS {
        if !game.here(obj)
            || OBJECTS[obj as usize].sounds[0].is_none()
            || game.prop[obj as usize] < 0
        {
            continue;
        }
        let mut state = game.prop[obj as usize];
        // (ESR) Some unpleasant magic on object states here. Ideally we'd
        // have liked the bird to be a normal object that we can use
        // state_change() on; can't do it, because there are actually two
        // different series of per-state birdsounds depending on whether the
        // player has drunk dragon's blood.
        if obj == BIRD {
            state += 3 * i32::from(game.blooded);
        }
        pspeak_with(
            game,
            obj,
            SpeakType::Hear,
            true,
            state,
            &[game.zzword.as_str().into()],
        );
        rspeak(game, NO_MESSAGE);
        if obj == BIRD && state == BIRD_ENDSTATE {
            destroy(game, BIRD);
        }
        return PhaseCode::ClearObj;
    }
    rspeak(game, ALL_SILENT);
    PhaseCode::ClearObj
}

/// Lock, unlock, no object given. Assume various things if present.
fn lock(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == INTRANSITIVE {
        if game.here(CLAM) {
            obj = CLAM;
        }
        if game.here(OYSTER) {
            obj = OYSTER;
        }
        if game.at(DOOR) {
            obj = DOOR;
        }
        if game.at(GRATE) {
            obj = GRATE;
        }
        if game.here(CHAIN) {
            obj = CHAIN;
        }
        if obj == INTRANSITIVE {
            rspeak(game, NOTHING_LOCKED);
            return PhaseCode::ClearObj;
        }
    }

    // Lock, unlock object. Special stuff for opening clam/oyster and for
    // chain.
    match obj {
        CHAIN => {
            if game.here(KEYS) {
                return chain(game, verb);
            }
            rspeak(game, NO_KEYS);
        }
        GRATE => {
            if !game.here(KEYS) {
                rspeak(game, NO_KEYS);
            } else if game.closng {
                rspeak(game, EXIT_CLOSED);
                if !game.panic {
                    game.clock2 = PANICTIME;
                }
                game.panic = true;
            } else {
                let state = if verb == LOCK {
                    GRATE_CLOSED
                } else {
                    GRATE_OPEN
                };
                state_change(game, GRATE, state);
            }
        }
        CLAM => {
            if verb == LOCK {
                rspeak(game, HUH_MAN);
            } else if !game.toting(TRIDENT) {
                rspeak(game, CLAM_OPENER);
            } else {
                destroy(game, CLAM);
                drop(game, OYSTER, game.loc);
                drop(game, PEARL, LOC_CULDESAC);
                rspeak(game, PEARL_FALLS);
            }
        }
        OYSTER => {
            let msg = if verb == LOCK {
                HUH_MAN
            } else if game.toting(OYSTER) {
                DROP_OYSTER
            } else if !game.toting(TRIDENT) {
                OYSTER_OPENER
            } else {
                OYSTER_OPENS
            };
            rspeak(game, msg);
        }
        DOOR => {
            let msg = if game.prop[DOOR as usize] == DOOR_UNRUSTED {
                OK_MAN
            } else {
                RUSTY_DOOR
            };
            rspeak(game, msg);
        }
        CAGE => rspeak(game, NO_LOCK),
        KEYS => rspeak(game, CANNOT_UNLOCK),
        _ => speak_action(game, verb),
    }

    PhaseCode::ClearObj
}

/// Pour. If no object, or object is bottle, assume contents of bottle.
/// Special tests for pouring water or oil on plant or rusty door.
fn pour(game: &mut Game, verb: Verb, mut obj: Obj) -> PhaseCode {
    if obj == BOTTLE || obj == INTRANSITIVE {
        obj = game.liquid();
    }
    if obj == NO_OBJECT {
        return PhaseCode::Unknown;
    }
    if !game.toting(obj) {
        speak_action(game, verb);
        return PhaseCode::ClearObj;
    }

    if obj != OIL && obj != WATER {
        rspeak(game, CANT_POUR);
        return PhaseCode::ClearObj;
    }
    if game.here(URN) && game.prop[URN as usize] == URN_EMPTY {
        return fill(game, verb, URN);
    }
    game.prop[BOTTLE as usize] = EMPTY_BOTTLE;
    game.place[obj as usize] = LOC_NOWHERE;
    if !(game.at(PLANT) || game.at(DOOR)) {
        rspeak(game, GROUND_WET);
        return PhaseCode::ClearObj;
    }
    if game.at(DOOR) {
        let state = if obj == OIL {
            DOOR_UNRUSTED
        } else {
            DOOR_RUSTED
        };
        state_change(game, DOOR, state);
        return PhaseCode::ClearObj;
    }
    if obj == WATER {
        // Cycle through the three plant states.
        let state = (game.prop[PLANT as usize] + 1) % 3;
        state_change(game, PLANT, state);
        game.prop[PLANT2 as usize] = game.prop[PLANT as usize];
        PhaseCode::Move
    } else {
        rspeak(game, SHAKING_LEAVES);
        PhaseCode::ClearObj
    }
}

/// Quit. Intransitive only. Verify intent and exit if that's what they
/// want.
fn quit(game: &mut Game) -> PhaseCode {
    if yes(
        game,
        ARBITRARY_MESSAGES[REALLY_QUIT as usize],
        ARBITRARY_MESSAGES[OK_MAN as usize],
        ARBITRARY_MESSAGES[OK_MAN as usize],
    ) {
        terminate(game, Termination::QuitGame);
    }
    PhaseCode::ClearObj
}

/// Read. Print stuff based on objtxt. Oyster (?) is special case.
fn read(game: &mut Game, command: &Command) -> PhaseCode {
    let mut obj = command.obj;
    if obj == INTRANSITIVE {
        // Combine the readable objects here so that more than one shows up
        // as a value above NOBJECTS.
        obj = NO_OBJECT;
        for i in 1..=NOBJECTS {
            if game.here(i) && OBJECTS[i as usize].texts[0].is_some() && game.prop[i as usize] >= 0
            {
                obj = obj * NOBJECTS + i;
            }
        }
        if obj > NOBJECTS || obj == NO_OBJECT || game.dark() {
            return PhaseCode::Unknown;
        }
    }

    if game.dark() {
        sspeak(NO_SEE, &command.word[0].raw);
    } else if obj == OYSTER && !game.clshnt && game.closed {
        game.clshnt = yes(
            game,
            ARBITRARY_MESSAGES[CLUE_QUERY as usize],
            ARBITRARY_MESSAGES[WAYOUT_CLUE as usize],
            ARBITRARY_MESSAGES[OK_MAN as usize],
        );
    } else if OBJECTS[obj as usize].texts[0].is_none() || game.prop[obj as usize] == STATE_NOTFOUND
    {
        speak_action(game, command.verb);
    } else {
        pspeak(game, obj, SpeakType::Study, true, game.prop[obj as usize]);
    }
    PhaseCode::ClearObj
}

/// Z'ZZZ (word gets recomputed at startup; different each game).
fn reservoir(game: &mut Game) -> PhaseCode {
    if !game.at(RESER) && game.loc != LOC_RESBOTTOM {
        rspeak(game, NOTHING_HAPPENS);
        return PhaseCode::ClearObj;
    }
    let state = if game.prop[RESER as usize] == WATERS_PARTED {
        WATERS_UNPARTED
    } else {
        WATERS_PARTED
    };
    state_change(game, RESER, state);
    if game.at(RESER) {
        return PhaseCode::ClearObj;
    }
    game.oldlc2 = game.loc;
    game.newloc = LOC_NOWHERE;
    rspeak(game, NOT_BRIGHT);
    PhaseCode::Terminate
}

/// Rub. Yields various snide remarks except for lit urn.
fn rub(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if obj == URN && game.prop[URN as usize] == URN_LIT {
        destroy(game, URN);
        drop(game, AMBER, game.loc);
        game.prop[AMBER as usize] = AMBER_IN_ROCK;
        game.tally -= 1;
        drop(game, CAVITY, game.loc);
        rspeak(game, URN_GENIES);
    } else if obj != LAMP {
        rspeak(game, PECULIAR_NOTHING);
    } else {
        speak_action(game, verb);
    }
    PhaseCode::ClearObj
}

/// Say. Echo WD2. Magic words override.
fn say(game: &mut Game, command: &Command) -> PhaseCode {
    let word = &command.word[1];
    if word.kind == WordType::Motion && [XYZZY, PLUGH, PLOVER].contains(&word.id) {
        return PhaseCode::Word2;
    }
    if word.kind == WordType::Action && word.id == PART {
        return reservoir(game);
    }
    if word.kind == WordType::Action && [FEE, FIE, FOE, FOO, FUM, PART].contains(&word.id) {
        return bigwords(game, word.id);
    }
    sspeak(OKEY_DOKEY, &word.raw);
    PhaseCode::ClearObj
}

fn throw_support(game: &mut Game, spk: Vocab) -> PhaseCode {
    rspeak(game, spk);
    drop(game, AXE, game.loc);
    PhaseCode::Move
}

/// Throw. Same as discard unless axe. Then same as attack except ignore
/// bird, and if dwarf is present then one might be killed. (Only way to do
/// so!) Axe also special for dragon, bear, and troll. Treasures special for
/// troll.
fn throw(game: &mut Game, command: &Command) -> PhaseCode {
    let obj = command.obj;
    if !game.toting(obj) {
        speak_action(game, command.verb);
        return PhaseCode::ClearObj;
    }
    if OBJECTS[obj as usize].is_treasure && game.at(TROLL) {
        // Snarf a treasure for the troll.
        let troll = &OBJECTS[TROLL as usize];
        drop(game, obj, LOC_NOWHERE);
        move_object(game, TROLL, LOC_NOWHERE);
        move_object(game, TROLL + NOBJECTS, IS_FREE);
        drop(game, TROLL2, troll.plac);
        drop(game, TROLL2 + NOBJECTS, troll.fixd);
        juggle(game, CHASM);
        rspeak(game, TROLL_SATISFIED);
        return PhaseCode::ClearObj;
    }
    if obj == FOOD && game.here(BEAR) {
        // But throwing food is another story.
        return feed(game, command.verb, BEAR);
    }
    if obj != AXE {
        return discard(game, command.verb, obj);
    }

    if atdwrf(game, game.loc) <= 0 {
        if game.at(DRAGON) && game.prop[DRAGON as usize] == DRAGON_BARS {
            return throw_support(game, DRAGON_SCALES);
        }
        if game.at(TROLL) {
            return throw_support(game, TROLL_RETURNS);
        }
        if game.at(OGRE) {
            return throw_support(game, OGRE_DODGE);
        }
        if game.here(BEAR) && game.prop[BEAR as usize] == UNTAMED_BEAR {
            // This'll teach them to throw the axe at the bear!
            drop(game, AXE, game.loc);
            game.fixed[AXE as usize] = IS_FIXED;
            juggle(game, BEAR);
            state_change(game, AXE, AXE_LOST);
            return PhaseCode::ClearObj;
        }
        let command = Command {
            obj: INTRANSITIVE,
            ..command.clone()
        };
        return attack(game, &command);
    }

    if randrange(game, NDWARVES as i32 + 1) < game.dflag {
        return throw_support(game, DWARF_DODGES);
    }
    let i = atdwrf(game, game.loc) as usize;
    game.dseen[i] = false;
    game.dloc[i] = LOC_NOWHERE;
    game.dkill += 1;
    let msg = if game.dkill == 1 {
        DWARF_SMOKE
    } else {
        KILLED_DWARF
    };
    throw_support(game, msg)
}

/// Wake. Only use is to disturb the dwarves.
fn wake(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if obj != DWARF || !game.closed {
        speak_action(game, verb);
        PhaseCode::ClearObj
    } else {
        rspeak(game, PROD_DWARF);
        PhaseCode::DwarfWake
    }
}

/// Parse a leading decimal integer the way C's strtol/atol do: skip
/// leading whitespace, accept an optional sign, stop at the first
/// non-digit, saturate on overflow, and return 0 if there are no digits.
fn parse_long(s: &str) -> i64 {
    let s = s.trim_start();
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut value: i64 = 0;
    for digit in digits.bytes().take_while(u8::is_ascii_digit) {
        let digit = i64::from(digit - b'0');
        value = value
            .checked_mul(10)
            .and_then(|v| {
                if negative {
                    v.checked_sub(digit)
                } else {
                    v.checked_add(digit)
                }
            })
            .unwrap_or(if negative { i64::MIN } else { i64::MAX });
        if value == i64::MIN || value == i64::MAX {
            break;
        }
    }
    value
}

/// Set seed.
fn seed(game: &mut Game, verb: Verb, arg: &str) -> PhaseCode {
    // As in C, the parsed long is truncated to 32 bits.
    let seed = parse_long(arg) as i32;
    speak_with(game, ACTIONS[verb as usize].message, &[seed.into()]);
    set_seed(game, seed);
    game.turns -= 1;
    PhaseCode::Top
}

/// Burn turns.
fn waste(game: &mut Game, verb: Verb, turns: Turn) -> PhaseCode {
    game.limit -= turns;
    speak_with(game, ACTIONS[verb as usize].message, &[game.limit.into()]);
    PhaseCode::Top
}

/// Wave. No effect unless waving rod at fissure or at bird.
fn wave(game: &mut Game, verb: Verb, obj: Obj) -> PhaseCode {
    if obj != ROD || !game.toting(obj) || (!game.here(BIRD) && (game.closng || !game.at(FISSURE))) {
        let msg = if !game.toting(obj) && (obj != ROD || !game.toting(ROD2)) {
            ARBITRARY_MESSAGES[ARENT_CARRYING as usize]
        } else {
            ACTIONS[verb as usize].message
        };
        speak(game, msg);
        return PhaseCode::ClearObj;
    }

    if game.prop[BIRD as usize] == BIRD_UNCAGED
        && game.loc == game.place[STEPS as usize]
        && game.prop[JADE as usize] == STATE_NOTFOUND
    {
        drop(game, JADE, game.loc);
        game.prop[JADE as usize] = STATE_FOUND;
        game.tally -= 1;
        rspeak(game, NECKLACE_FLY);
        return PhaseCode::ClearObj;
    }

    let bird_flies = if game.prop[BIRD as usize] == BIRD_CAGED {
        CAGE_FLY
    } else {
        FREE_FLY
    };
    if game.closed {
        rspeak(game, bird_flies);
        return PhaseCode::DwarfWake;
    }
    if game.closng || !game.at(FISSURE) {
        rspeak(game, bird_flies);
        return PhaseCode::ClearObj;
    }
    if game.here(BIRD) {
        rspeak(game, bird_flies);
    }

    let state = if game.prop[FISSURE as usize] == BRIDGED {
        UNBRIDGED
    } else {
        BRIDGED
    };
    state_change(game, FISSURE, state);
    PhaseCode::ClearObj
}

/// Analyse a verb. Remember what it was, go back for object if second word
/// unless verb is "say", which snarfs arbitrary second word.
pub fn action(game: &mut Game, command: &Command) -> PhaseCode {
    let mut command = command.clone();

    // Previously, actions that result in a message, but don't do anything
    // further were called "specials". Now they're handled here as normal
    // actions. If noaction is true, then we spit out the message and return.
    if ACTIONS[command.verb as usize].noaction {
        speak_action(game, command.verb);
        return PhaseCode::ClearObj;
    }

    if command.part == SpeechPart::Unknown {
        // Analyse an object word. See if the thing is here, whether we've
        // got a verb yet, and so on. Object must be here unless verb is
        // "find" or "invent(ory)" (and no new verb yet to be analysed).
        // Water and oil are also funny, since they are never actually
        // dropped at any location, but might be here inside the bottle or
        // urn or as a feature of the location.
        let obj = command.obj;
        if game.here(obj)
            || (obj == DWARF && atdwrf(game, game.loc) > 0)
            || (game.liquid() == obj && game.here(BOTTLE))
            || obj == liqloc(game.loc)
        {
            // The object is here.
        } else if obj == OIL && game.here(URN) && game.prop[URN as usize] != URN_EMPTY {
            command.obj = URN;
        } else if obj == PLANT && game.at(PLANT2) && game.prop[PLANT2 as usize] != PLANT_THIRSTY {
            command.obj = PLANT2;
        } else if obj == KNIFE && game.knfloc == game.loc {
            game.knfloc = -1;
            rspeak(game, KNIVES_VANISH);
            return PhaseCode::ClearObj;
        } else if obj == ROD && game.here(ROD2) {
            command.obj = ROD2;
        } else if (command.verb == FIND || command.verb == INVENTORY)
            && (command.word[1].id == WORD_EMPTY || command.word[1].id == WORD_NOT_FOUND)
        {
            // Finding something that isn't here is fine.
        } else {
            sspeak(NO_SEE, &command.word[0].raw);
            return PhaseCode::ClearObj;
        }

        if command.verb != 0 {
            command.part = SpeechPart::Transitive;
        }
    }

    match command.part {
        SpeechPart::Intransitive => {
            if !command.word[1].raw.is_empty() && command.verb != SAY {
                return PhaseCode::Word2;
            }
            if command.verb == SAY {
                // KEYS is not special, anything not NO_OBJECT or
                // INTRANSITIVE will do here. We're preventing interpretation
                // as an intransitive verb when the word is unknown.
                command.obj = if command.word[1].raw.is_empty() {
                    NO_OBJECT
                } else {
                    KEYS
                };
            }
            if command.obj == NO_OBJECT || command.obj == INTRANSITIVE {
                intransitive_action(game, &mut command)
            } else {
                transitive_action(game, &command)
            }
        }
        SpeechPart::Transitive => transitive_action(game, &command),
        SpeechPart::Unknown => {
            // Unknown verb, couldn't deduce object - might need hint.
            sspeak(WHAT_DO, &command.word[0].raw);
            PhaseCode::CheckHint
        }
    }
}

/// Analyse an intransitive verb (ie, no object given yet).
fn intransitive_action(game: &mut Game, command: &mut Command) -> PhaseCode {
    let verb = command.verb;
    match verb {
        CARRY => vcarry(game, verb, INTRANSITIVE),
        DROP | SAY | WAVE | TAME | RUB | THROW | FIND | FEED | BREAK | WAKE => PhaseCode::Unknown,
        UNLOCK | LOCK => lock(game, verb, INTRANSITIVE),
        NOTHING => {
            rspeak(game, OK_MAN);
            PhaseCode::ClearObj
        }
        LIGHT => light(game, verb, INTRANSITIVE),
        EXTINGUISH => extinguish(game, verb, INTRANSITIVE),
        GO => {
            speak_action(game, verb);
            PhaseCode::ClearObj
        }
        ATTACK => {
            command.obj = INTRANSITIVE;
            attack(game, command)
        }
        POUR => pour(game, verb, INTRANSITIVE),
        EAT => eat(game, verb, INTRANSITIVE),
        DRINK => drink(game, verb, INTRANSITIVE),
        QUIT => quit(game),
        INVENTORY => inven(game),
        FILL => fill(game, verb, INTRANSITIVE),
        BLAST => {
            blast(game);
            PhaseCode::ClearObj
        }
        SCORE => {
            score(game, Termination::ScoreGame);
            PhaseCode::ClearObj
        }
        FEE | FIE | FOE | FOO | FUM => bigwords(game, command.word[0].id),
        BRIEF => brief(game),
        READ => {
            command.obj = INTRANSITIVE;
            read(game, command)
        }
        SAVE => suspend(game),
        RESUME => resume(game),
        FLY => fly(game, verb, INTRANSITIVE),
        LISTEN => listen(game),
        PART => reservoir(game),
        SEED | WASTE => {
            rspeak(game, NUMERIC_REQUIRED);
            PhaseCode::Top
        }
        _ => bug(BugType::IntransitiveActionVerbExceedsGotoList),
    }
}

/// Analyse a transitive verb.
fn transitive_action(game: &mut Game, command: &Command) -> PhaseCode {
    let (verb, obj) = (command.verb, command.obj);
    match verb {
        CARRY => vcarry(game, verb, obj),
        DROP => discard(game, verb, obj),
        SAY => say(game, command),
        UNLOCK | LOCK => lock(game, verb, obj),
        NOTHING => {
            rspeak(game, OK_MAN);
            PhaseCode::ClearObj
        }
        LIGHT => light(game, verb, obj),
        EXTINGUISH => extinguish(game, verb, obj),
        WAVE => wave(game, verb, obj),
        TAME | GO | QUIT | SCORE | FEE | FIE | FOE | FOO | FUM | BRIEF | SAVE | RESUME | LISTEN => {
            speak_action(game, verb);
            PhaseCode::ClearObj
        }
        ATTACK => attack(game, command),
        POUR => pour(game, verb, obj),
        EAT => eat(game, verb, obj),
        DRINK => drink(game, verb, obj),
        RUB => rub(game, verb, obj),
        THROW => throw(game, command),
        FIND | INVENTORY => find(game, verb, obj),
        FEED => feed(game, verb, obj),
        FILL => fill(game, verb, obj),
        BLAST => {
            blast(game);
            PhaseCode::ClearObj
        }
        READ => read(game, command),
        BREAK => vbreak(game, verb, obj),
        WAKE => wake(game, verb, obj),
        FLY => fly(game, verb, obj),
        // This case should never happen - here only as placeholder.
        PART => reservoir(game),
        SEED => seed(game, verb, &command.word[1].raw),
        // As in C, the parsed long is truncated to 32 bits.
        WASTE => waste(game, verb, parse_long(&command.word[1].raw) as Turn),
        _ => bug(BugType::TransitiveActionVerbExceedsGotoList),
    }
}
