//! Safe, typed view of the dungeon tables.
//!
//! TRANSITIONAL: `dungeon.rs` still holds the raw c2rust tables. This module
//! exposes them through the final Rust types (and the constants from
//! `dungeon.h`) so converted modules can use them without `unsafe`. When
//! `dungeon.rs` itself is converted, these types and constants move there and
//! this module is deleted; callers only need to change their `use` line.

use std::ffi::{c_char, CStr};
use std::ops::Deref;
use std::ptr::addr_of;
use std::sync::OnceLock;

use super::dungeon as raw;

/// Index into the locations table.
pub type Loc = i32;
/// Index into the objects table.
pub type Obj = i32;
/// Index into a vocabulary table (messages or motions).
pub type Vocab = i32;
/// Index into the actions table.
pub type Verb = i32;

#[derive(Debug, Clone, Copy)]
pub struct Descriptions {
    pub small: Option<&'static str>,
    pub big: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Location {
    pub description: Descriptions,
    pub sound: Vocab,
    pub loud: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Object {
    pub words: &'static [&'static str],
    pub inventory: Option<&'static str>,
    pub plac: Loc,
    pub fixd: Loc,
    pub is_treasure: bool,
    pub descriptions: &'static [Option<&'static str>],
    pub sounds: &'static [Option<&'static str>],
    pub texts: &'static [Option<&'static str>],
    pub changes: &'static [Option<&'static str>],
}

#[derive(Debug, Clone, Copy)]
pub struct Obituary {
    pub query: &'static str,
    pub yes_response: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct TurnThreshold {
    pub threshold: i32,
    pub point_loss: i32,
    pub message: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct Class {
    pub threshold: i32,
    pub message: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Hint {
    pub number: i32,
    pub turns: i32,
    pub penalty: i32,
    pub question: &'static str,
    pub hint: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct Motion {
    pub words: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct Action {
    pub words: &'static [&'static str],
    pub message: Option<&'static str>,
    pub noaction: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CondType {
    Goto,
    Pct,
    Carry,
    With,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestType {
    Goto,
    Special,
    Speak,
}

#[derive(Debug, Clone, Copy)]
pub struct TravelOp {
    pub motion: Vocab,
    pub condtype: CondType,
    pub condarg1: i32,
    pub condarg2: i32,
    pub desttype: DestType,
    pub destval: i32,
    pub nodwarves: bool,
    pub stop: bool,
}

impl TravelOp {
    /// True if this entry is an unconditional forced move.
    pub fn terminates(&self) -> bool {
        self.motion == 1
    }
}

pub const IGNORE: &str = "LXGZI";

/// no sound
pub const SILENT: Vocab = -1;

// Condition bits
/// Light
pub const COND_LIT: i32 = 0;
/// If bit 2 is on: on for oil, off for water
pub const COND_OILY: i32 = 1;
/// Liquid asset, see bit 1
pub const COND_FLUID: i32 = 2;
/// Pirate doesn't go here unless following
pub const COND_NOARRR: i32 = 3;
/// Cannot use "back" to move away
pub const COND_NOBACK: i32 = 4;
pub const COND_ABOVE: i32 = 5;
/// Deep - e.g where dwarves are active
pub const COND_DEEP: i32 = 6;
/// In the forest
pub const COND_FOREST: i32 = 7;
/// Only one way in or out of here
pub const COND_FORCED: i32 = 8;
/// Base for location hint bits
pub const COND_HBASE: i32 = 10;
/// Trying to get into cave
pub const COND_HCAVE: i32 = 11;
/// Trying to catch bird
pub const COND_HBIRD: i32 = 12;
/// Trying to deal with snake
pub const COND_HSNAKE: i32 = 13;
/// Lost in maze
pub const COND_HMAZE: i32 = 14;
/// Pondering dark room
pub const COND_HDARK: i32 = 15;
/// At Witt's End
pub const COND_HWITT: i32 = 16;
/// Cliff with urn
pub const COND_HCLIFF: i32 = 17;
/// Lost in forest
pub const COND_HWOODS: i32 = 18;
/// Trying to deal with ogre
pub const COND_HOGRE: i32 = 19;
/// Found all treasures except jade
pub const COND_HJADE: i32 = 20;
pub const NLOCATIONS: Loc = 184;
pub const NOBJECTS: Obj = 69;
pub const NHINTS: usize = 10;
pub const NCLASSES: usize = 10;
pub const NDEATHS: i32 = 3;
pub const NTHRESHOLDS: usize = 4;
pub const NMOTIONS: usize = 76;
pub const NACTIONS: usize = 58;
pub const NTRAVEL: usize = 878;
pub const NKEYS: usize = 185;
pub const BIRD_ENDSTATE: i32 = 5;

// States for LAMP
pub const LAMP_DARK: i32 = 0;
pub const LAMP_BRIGHT: i32 = 1;

// States for GRATE
pub const GRATE_CLOSED: i32 = 0;
pub const GRATE_OPEN: i32 = 1;

// States for STEPS
pub const STEPS_DOWN: i32 = 0;
pub const STEPS_UP: i32 = 1;

// States for BIRD
pub const BIRD_UNCAGED: i32 = 0;
pub const BIRD_CAGED: i32 = 1;
pub const BIRD_FOREST_UNCAGED: i32 = 2;

// States for DOOR
pub const DOOR_RUSTED: i32 = 0;
pub const DOOR_UNRUSTED: i32 = 1;

// States for SNAKE
pub const SNAKE_BLOCKS: i32 = 0;
pub const SNAKE_CHASED: i32 = 1;

// States for FISSURE
pub const UNBRIDGED: i32 = 0;
pub const BRIDGED: i32 = 1;

// States for BOTTLE
pub const WATER_BOTTLE: i32 = 0;
pub const EMPTY_BOTTLE: i32 = 1;
pub const OIL_BOTTLE: i32 = 2;

// States for MIRROR
pub const MIRROR_UNBROKEN: i32 = 0;
pub const MIRROR_BROKEN: i32 = 1;

// States for PLANT
pub const PLANT_THIRSTY: i32 = 0;
pub const PLANT_BELLOWING: i32 = 1;
pub const PLANT_GROWN: i32 = 2;

// States for AXE
pub const AXE_HERE: i32 = 0;
pub const AXE_LOST: i32 = 1;

// States for DRAGON
pub const DRAGON_BARS: i32 = 0;
pub const DRAGON_DEAD: i32 = 1;
pub const DRAGON_BLOODLESS: i32 = 2;

// States for CHASM
pub const TROLL_BRIDGE: i32 = 0;
pub const BRIDGE_WRECKED: i32 = 1;

// States for TROLL
pub const TROLL_UNPAID: i32 = 0;
pub const TROLL_PAIDONCE: i32 = 1;
pub const TROLL_GONE: i32 = 2;

// States for BEAR
pub const UNTAMED_BEAR: i32 = 0;
pub const SITTING_BEAR: i32 = 1;
pub const CONTENTED_BEAR: i32 = 2;
pub const BEAR_DEAD: i32 = 3;

// States for VEND
pub const VEND_BLOCKS: i32 = 0;
pub const VEND_UNBLOCKS: i32 = 1;

// States for BATTERY
pub const FRESH_BATTERIES: i32 = 0;
pub const DEAD_BATTERIES: i32 = 1;

// States for URN
pub const URN_EMPTY: i32 = 0;
pub const URN_DARK: i32 = 1;
pub const URN_LIT: i32 = 2;

// States for CAVITY
pub const CAVITY_FULL: i32 = 0;
pub const CAVITY_EMPTY: i32 = 1;

// States for RESER
pub const WATERS_UNPARTED: i32 = 0;
pub const WATERS_PARTED: i32 = 1;

// States for SIGN
pub const INGAME_SIGN: i32 = 0;
pub const ENDGAME_SIGN: i32 = 1;

// States for EGGS
pub const EGGS_HERE: i32 = 0;
pub const EGGS_VANISHED: i32 = 1;
pub const EGGS_DONE: i32 = 2;

// States for VASE
pub const VASE_WHOLE: i32 = 0;
pub const VASE_DROPPED: i32 = 1;
pub const VASE_BROKEN: i32 = 2;

// States for RUG
pub const RUG_FLOOR: i32 = 0;
pub const RUG_DRAGON: i32 = 1;
pub const RUG_HOVER: i32 = 2;

// States for CHAIN
pub const CHAIN_HEAP: i32 = 0;
pub const CHAINING_BEAR: i32 = 1;
pub const CHAIN_FIXED: i32 = 2;

// States for AMBER
pub const AMBER_IN_URN: i32 = 0;
pub const AMBER_IN_ROCK: i32 = 1;

// Message numbers (indexes into `ARBITRARY_MESSAGES`).
pub const NO_MESSAGE: Vocab = 0;
pub const CAVE_NEARBY: Vocab = 1;
pub const DWARF_BLOCK: Vocab = 2;
pub const DWARF_RAN: Vocab = 3;
pub const DWARF_PACK: Vocab = 4;
pub const DWARF_SINGLE: Vocab = 5;
pub const KNIFE_THROWN: Vocab = 6;
pub const SAYS_PLUGH: Vocab = 7;
pub const GETS_YOU: Vocab = 8;
pub const MISSES_YOU: Vocab = 9;
pub const UNSURE_FACING: Vocab = 10;
pub const NO_INOUT_HERE: Vocab = 11;
pub const CANT_APPLY: Vocab = 12;
pub const AM_GAME: Vocab = 13;
pub const NO_MORE_DETAIL: Vocab = 14;
pub const PITCH_DARK: Vocab = 15;
pub const W_IS_WEST: Vocab = 16;
pub const REALLY_QUIT: Vocab = 17;
pub const PIT_FALL: Vocab = 18;
pub const ALREADY_CARRYING: Vocab = 19;
pub const YOU_JOKING: Vocab = 20;
pub const BIRD_EVADES: Vocab = 21;
pub const CANNOT_CARRY: Vocab = 22;
pub const NOTHING_LOCKED: Vocab = 23;
pub const ARENT_CARRYING: Vocab = 24;
pub const BIRD_ATTACKS: Vocab = 25;
pub const NO_KEYS: Vocab = 26;
pub const NO_LOCK: Vocab = 27;
pub const NOT_LOCKABLE: Vocab = 28;
pub const ALREADY_LOCKED: Vocab = 29;
pub const ALREADY_UNLOCKED: Vocab = 30;
pub const BEAR_BLOCKS: Vocab = 31;
pub const NOTHING_HAPPENS: Vocab = 32;
pub const WHERE_QUERY: Vocab = 33;
pub const NO_TARGET: Vocab = 34;
pub const BIRD_DEAD: Vocab = 35;
pub const SNAKE_WARNING: Vocab = 36;
pub const KILLED_DWARF: Vocab = 37;
pub const DWARF_DODGES: Vocab = 38;
pub const BARE_HANDS_QUERY: Vocab = 39;
pub const BAD_DIRECTION: Vocab = 40;
pub const TWO_WORDS: Vocab = 41;
pub const OK_MAN: Vocab = 42;
pub const CANNOT_UNLOCK: Vocab = 43;
pub const FUTILE_CRAWL: Vocab = 44;
pub const FOLLOW_STREAM: Vocab = 45;
pub const NEED_DETAIL: Vocab = 46;
pub const NEARBY: Vocab = 47;
pub const OGRE_SNARL: Vocab = 48;
pub const HUH_MAN: Vocab = 49;
pub const WELCOME_YOU: Vocab = 50;
pub const REQUIRES_DYNAMITE: Vocab = 51;
pub const FEET_WET: Vocab = 52;
pub const LOST_APPETITE: Vocab = 53;
pub const THANKS_DELICIOUS: Vocab = 54;
pub const PECULIAR_NOTHING: Vocab = 55;
pub const GROUND_WET: Vocab = 56;
pub const CANT_POUR: Vocab = 57;
pub const WHICH_WAY: Vocab = 58;
pub const FORGOT_PATH: Vocab = 59;
pub const CARRY_LIMIT: Vocab = 60;
pub const GRATE_NOWAY: Vocab = 61;
pub const YOU_HAVEIT: Vocab = 62;
pub const DONT_FIT: Vocab = 63;
pub const CROSS_BRIDGE: Vocab = 64;
pub const NO_CROSS: Vocab = 65;
pub const NO_CARRY: Vocab = 66;
pub const NOW_HOLDING: Vocab = 67;
pub const BIRD_PINING: Vocab = 68;
pub const BIRD_DEVOURED: Vocab = 69;
pub const NOTHING_EDIBLE: Vocab = 70;
pub const REALLY_MAD: Vocab = 71;
pub const NO_CONTAINER: Vocab = 72;
pub const BOTTLE_FULL: Vocab = 73;
pub const NO_LIQUID: Vocab = 74;
pub const RIDICULOUS_ATTEMPT: Vocab = 75;
pub const RUSTY_DOOR: Vocab = 76;
pub const SHAKING_LEAVES: Vocab = 77;
pub const DEEP_ROOTS: Vocab = 78;
pub const KNIVES_VANISH: Vocab = 79;
pub const MUST_DROP: Vocab = 80;
pub const CLAM_BLOCKER: Vocab = 81;
pub const OYSTER_BLOCKER: Vocab = 82;
pub const DROP_OYSTER: Vocab = 83;
pub const CLAM_OPENER: Vocab = 84;
pub const OYSTER_OPENER: Vocab = 85;
pub const PEARL_FALLS: Vocab = 86;
pub const OYSTER_OPENS: Vocab = 87;
pub const WAY_BLOCKED: Vocab = 88;
pub const PIRATE_RUSTLES: Vocab = 89;
pub const PIRATE_POUNCES: Vocab = 90;
pub const CAVE_CLOSING: Vocab = 91;
pub const EXIT_CLOSED: Vocab = 92;
pub const DEATH_CLOSING: Vocab = 93;
pub const CAVE_CLOSED: Vocab = 94;
pub const VICTORY_MESSAGE: Vocab = 95;
pub const DEFEAT_MESSAGE: Vocab = 96;
pub const SPLATTER_MESSAGE: Vocab = 97;
pub const DWARVES_AWAKEN: Vocab = 98;
pub const UNHAPPY_BIRD: Vocab = 99;
pub const NEEDED_NEARBY: Vocab = 100;
pub const NOT_CONNECTED: Vocab = 101;
pub const TAME_BEAR: Vocab = 102;
pub const WITHOUT_SUSPENDS: Vocab = 103;
pub const FILL_INVALID: Vocab = 104;
pub const SHATTER_VASE: Vocab = 105;
pub const BEYOND_POWER: Vocab = 106;
pub const NOT_KNOWHOW: Vocab = 107;
pub const TOO_FAR: Vocab = 108;
pub const DWARF_SMOKE: Vocab = 109;
pub const SHELL_IMPERVIOUS: Vocab = 110;
pub const START_OVER: Vocab = 111;
pub const WELL_POINTLESS: Vocab = 112;
pub const DRAGON_SCALES: Vocab = 113;
pub const NASTY_DRAGON: Vocab = 114;
pub const BIRD_BURNT: Vocab = 115;
pub const BRIEF_CONFIRM: Vocab = 116;
pub const ROCKY_TROLL: Vocab = 117;
pub const TROLL_RETURNS: Vocab = 118;
pub const TROLL_SATISFIED: Vocab = 119;
pub const TROLL_BLOCKS: Vocab = 120;
pub const BRIDGE_GONE: Vocab = 121;
pub const BEAR_HANDS: Vocab = 122;
pub const BEAR_CONFUSED: Vocab = 123;
pub const ALREADY_DEAD: Vocab = 124;
pub const BEAR_CHAINED: Vocab = 125;
pub const STILL_LOCKED: Vocab = 126;
pub const CHAIN_UNLOCKED: Vocab = 127;
pub const CHAIN_LOCKED: Vocab = 128;
pub const NO_LOCKSITE: Vocab = 129;
pub const WANT_HINT: Vocab = 130;
pub const TROLL_VICES: Vocab = 131;
pub const LAMP_DIM: Vocab = 132;
pub const LAMP_OUT: Vocab = 133;
pub const PLEASE_ANSWER: Vocab = 134;
pub const PIRATE_SPOTTED: Vocab = 135;
pub const GET_BATTERIES: Vocab = 136;
pub const REPLACE_BATTERIES: Vocab = 137;
pub const MISSING_BATTERIES: Vocab = 138;
pub const REMOVE_MESSAGE: Vocab = 139;
pub const CLUE_QUERY: Vocab = 140;
pub const WAYOUT_CLUE: Vocab = 141;
pub const DONT_UNDERSTAND: Vocab = 142;
pub const HAND_PASSTHROUGH: Vocab = 143;
pub const PROD_DWARF: Vocab = 144;
pub const THIS_ACCEPTABLE: Vocab = 145;
pub const OGRE_FULL: Vocab = 146;
pub const OGRE_DODGE: Vocab = 147;
pub const OGRE_PANIC1: Vocab = 148;
pub const OGRE_PANIC2: Vocab = 149;
pub const FREE_FLY: Vocab = 150;
pub const CAGE_FLY: Vocab = 151;
pub const NECKLACE_FLY: Vocab = 152;
pub const WATER_URN: Vocab = 153;
pub const OIL_URN: Vocab = 154;
pub const FULL_URN: Vocab = 155;
pub const URN_NOPOUR: Vocab = 156;
pub const URN_NOBUDGE: Vocab = 157;
pub const URN_GENIES: Vocab = 158;
pub const DOUGHNUT_HOLES: Vocab = 159;
pub const GEM_FITS: Vocab = 160;
pub const RUG_RISES: Vocab = 161;
pub const RUG_WIGGLES: Vocab = 162;
pub const RUG_SETTLES: Vocab = 163;
pub const RUG_HOVERS: Vocab = 164;
pub const RUG_NOTHING1: Vocab = 165;
pub const RUG_NOTHING2: Vocab = 166;
pub const FLAP_ARMS: Vocab = 167;
pub const RUG_GOES: Vocab = 168;
pub const RUG_RETURNS: Vocab = 169;
pub const ALL_SILENT: Vocab = 170;
pub const STREAM_GURGLES: Vocab = 171;
pub const WIND_WHISTLES: Vocab = 172;
pub const STREAM_SPLASHES: Vocab = 173;
pub const NO_MEANING: Vocab = 174;
pub const MURMURING_SNORING: Vocab = 175;
pub const SNAKES_HISSING: Vocab = 176;
pub const DULL_RUMBLING: Vocab = 177;
pub const LOUD_ROAR: Vocab = 178;
pub const TOTAL_ROAR: Vocab = 179;
pub const BIRD_CRAP: Vocab = 180;
pub const FEW_DROPS: Vocab = 181;
pub const NOT_BRIGHT: Vocab = 182;
pub const TOOK_LONG: Vocab = 183;
pub const UPSTREAM_DOWNSTREAM: Vocab = 184;
pub const FOREST_QUERY: Vocab = 185;
pub const WATERS_CRASHING: Vocab = 186;
pub const THROWN_KNIVES: Vocab = 187;
pub const MULTIPLE_HITS: Vocab = 188;
pub const ONE_HIT: Vocab = 189;
pub const NONE_HIT: Vocab = 190;
pub const DONT_KNOW: Vocab = 191;
pub const WHAT_DO: Vocab = 192;
pub const NO_SEE: Vocab = 193;
pub const DO_WHAT: Vocab = 194;
pub const OKEY_DOKEY: Vocab = 195;
pub const GARNERED_POINTS: Vocab = 196;
pub const SUSPEND_WARNING: Vocab = 197;
pub const HINT_COST: Vocab = 198;
pub const TOTAL_SCORE: Vocab = 199;
pub const NEXT_HIGHER: Vocab = 200;
pub const NO_HIGHER: Vocab = 201;
pub const OFF_SCALE: Vocab = 202;
pub const RESUME_HELP: Vocab = 203;
pub const RESUME_ABANDON: Vocab = 204;
pub const VERSION_SKEW: Vocab = 205;
pub const TWIST_TURN: Vocab = 206;
pub const GO_UNNEEDED: Vocab = 207;
pub const NUMERIC_REQUIRED: Vocab = 208;

// Location numbers (indexes into `LOCATIONS`).
pub const LOC_NOWHERE: Loc = 0;
pub const LOC_START: Loc = 1;
pub const LOC_HILL: Loc = 2;
pub const LOC_BUILDING: Loc = 3;
pub const LOC_VALLEY: Loc = 4;
pub const LOC_ROADEND: Loc = 5;
pub const LOC_CLIFF: Loc = 6;
pub const LOC_SLIT: Loc = 7;
pub const LOC_GRATE: Loc = 8;
pub const LOC_BELOWGRATE: Loc = 9;
pub const LOC_COBBLE: Loc = 10;
pub const LOC_DEBRIS: Loc = 11;
pub const LOC_AWKWARD: Loc = 12;
pub const LOC_BIRD: Loc = 13;
pub const LOC_PITTOP: Loc = 14;
pub const LOC_MISTHALL: Loc = 15;
pub const LOC_CRACK: Loc = 16;
pub const LOC_EASTBANK: Loc = 17;
pub const LOC_NUGGET: Loc = 18;
pub const LOC_KINGHALL: Loc = 19;
pub const LOC_NECKBROKE: Loc = 20;
pub const LOC_NOMAKE: Loc = 21;
pub const LOC_DOME: Loc = 22;
pub const LOC_WESTEND: Loc = 23;
pub const LOC_EASTPIT: Loc = 24;
pub const LOC_WESTPIT: Loc = 25;
pub const LOC_CLIMBSTALK: Loc = 26;
pub const LOC_WESTBANK: Loc = 27;
pub const LOC_FLOORHOLE: Loc = 28;
pub const LOC_SOUTHSIDE: Loc = 29;
pub const LOC_WESTSIDE: Loc = 30;
pub const LOC_BUILDING1: Loc = 31;
pub const LOC_SNAKEBLOCK: Loc = 32;
pub const LOC_Y2: Loc = 33;
pub const LOC_JUMBLE: Loc = 34;
pub const LOC_WINDOW1: Loc = 35;
pub const LOC_BROKEN: Loc = 36;
pub const LOC_SMALLPITBRINK: Loc = 37;
pub const LOC_SMALLPIT: Loc = 38;
pub const LOC_DUSTY: Loc = 39;
pub const LOC_PARALLEL1: Loc = 40;
pub const LOC_MISTWEST: Loc = 41;
pub const LOC_ALIKE1: Loc = 42;
pub const LOC_ALIKE2: Loc = 43;
pub const LOC_ALIKE3: Loc = 44;
pub const LOC_ALIKE4: Loc = 45;
pub const LOC_DEADEND1: Loc = 46;
pub const LOC_DEADEND2: Loc = 47;
pub const LOC_DEADEND3: Loc = 48;
pub const LOC_ALIKE5: Loc = 49;
pub const LOC_ALIKE6: Loc = 50;
pub const LOC_ALIKE7: Loc = 51;
pub const LOC_ALIKE8: Loc = 52;
pub const LOC_ALIKE9: Loc = 53;
pub const LOC_DEADEND4: Loc = 54;
pub const LOC_ALIKE10: Loc = 55;
pub const LOC_DEADEND5: Loc = 56;
pub const LOC_PITBRINK: Loc = 57;
pub const LOC_DEADEND6: Loc = 58;
pub const LOC_PARALLEL2: Loc = 59;
pub const LOC_LONGEAST: Loc = 60;
pub const LOC_LONGWEST: Loc = 61;
pub const LOC_CROSSOVER: Loc = 62;
pub const LOC_DEADEND7: Loc = 63;
pub const LOC_COMPLEX: Loc = 64;
pub const LOC_BEDQUILT: Loc = 65;
pub const LOC_SWISSCHEESE: Loc = 66;
pub const LOC_EASTEND: Loc = 67;
pub const LOC_SLAB: Loc = 68;
pub const LOC_SECRET1: Loc = 69;
pub const LOC_SECRET2: Loc = 70;
pub const LOC_THREEJUNCTION: Loc = 71;
pub const LOC_LOWROOM: Loc = 72;
pub const LOC_DEADCRAWL: Loc = 73;
pub const LOC_SECRET3: Loc = 74;
pub const LOC_WIDEPLACE: Loc = 75;
pub const LOC_TIGHTPLACE: Loc = 76;
pub const LOC_TALL: Loc = 77;
pub const LOC_BOULDERS1: Loc = 78;
pub const LOC_SEWER: Loc = 79;
pub const LOC_ALIKE11: Loc = 80;
pub const LOC_DEADEND8: Loc = 81;
pub const LOC_DEADEND9: Loc = 82;
pub const LOC_ALIKE12: Loc = 83;
pub const LOC_ALIKE13: Loc = 84;
pub const LOC_DEADEND10: Loc = 85;
pub const LOC_DEADEND11: Loc = 86;
pub const LOC_ALIKE14: Loc = 87;
pub const LOC_NARROW: Loc = 88;
pub const LOC_NOCLIMB: Loc = 89;
pub const LOC_PLANTTOP: Loc = 90;
pub const LOC_INCLINE: Loc = 91;
pub const LOC_GIANTROOM: Loc = 92;
pub const LOC_CAVEIN: Loc = 93;
pub const LOC_IMMENSE: Loc = 94;
pub const LOC_WATERFALL: Loc = 95;
pub const LOC_SOFTROOM: Loc = 96;
pub const LOC_ORIENTAL: Loc = 97;
pub const LOC_MISTY: Loc = 98;
pub const LOC_ALCOVE: Loc = 99;
pub const LOC_PLOVER: Loc = 100;
pub const LOC_DARKROOM: Loc = 101;
pub const LOC_ARCHED: Loc = 102;
pub const LOC_SHELLROOM: Loc = 103;
pub const LOC_SLOPING1: Loc = 104;
pub const LOC_CULDESAC: Loc = 105;
pub const LOC_ANTEROOM: Loc = 106;
pub const LOC_DIFFERENT1: Loc = 107;
pub const LOC_WITTSEND: Loc = 108;
pub const LOC_MIRRORCANYON: Loc = 109;
pub const LOC_WINDOW2: Loc = 110;
pub const LOC_TOPSTALACTITE: Loc = 111;
pub const LOC_DIFFERENT2: Loc = 112;
pub const LOC_RESERVOIR: Loc = 113;
pub const LOC_DEADEND12: Loc = 114;
pub const LOC_NE: Loc = 115;
pub const LOC_SW: Loc = 116;
pub const LOC_SWCHASM: Loc = 117;
pub const LOC_WINDING: Loc = 118;
pub const LOC_SECRET4: Loc = 119;
pub const LOC_SECRET5: Loc = 120;
pub const LOC_SECRET6: Loc = 121;
pub const LOC_NECHASM: Loc = 122;
pub const LOC_CORRIDOR: Loc = 123;
pub const LOC_FORK: Loc = 124;
pub const LOC_WARMWALLS: Loc = 125;
pub const LOC_BREATHTAKING: Loc = 126;
pub const LOC_BOULDERS2: Loc = 127;
pub const LOC_LIMESTONE: Loc = 128;
pub const LOC_BARRENFRONT: Loc = 129;
pub const LOC_BARRENROOM: Loc = 130;
pub const LOC_DIFFERENT3: Loc = 131;
pub const LOC_DIFFERENT4: Loc = 132;
pub const LOC_DIFFERENT5: Loc = 133;
pub const LOC_DIFFERENT6: Loc = 134;
pub const LOC_DIFFERENT7: Loc = 135;
pub const LOC_DIFFERENT8: Loc = 136;
pub const LOC_DIFFERENT9: Loc = 137;
pub const LOC_DIFFERENT10: Loc = 138;
pub const LOC_DIFFERENT11: Loc = 139;
pub const LOC_DEADEND13: Loc = 140;
pub const LOC_ROUGHHEWN: Loc = 141;
pub const LOC_BADDIRECTION: Loc = 142;
pub const LOC_LARGE: Loc = 143;
pub const LOC_STOREROOM: Loc = 144;
pub const LOC_FOREST1: Loc = 145;
pub const LOC_FOREST2: Loc = 146;
pub const LOC_FOREST3: Loc = 147;
pub const LOC_FOREST4: Loc = 148;
pub const LOC_FOREST5: Loc = 149;
pub const LOC_FOREST6: Loc = 150;
pub const LOC_FOREST7: Loc = 151;
pub const LOC_FOREST8: Loc = 152;
pub const LOC_FOREST9: Loc = 153;
pub const LOC_FOREST10: Loc = 154;
pub const LOC_FOREST11: Loc = 155;
pub const LOC_FOREST12: Loc = 156;
pub const LOC_FOREST13: Loc = 157;
pub const LOC_FOREST14: Loc = 158;
pub const LOC_FOREST15: Loc = 159;
pub const LOC_FOREST16: Loc = 160;
pub const LOC_FOREST17: Loc = 161;
pub const LOC_FOREST18: Loc = 162;
pub const LOC_FOREST19: Loc = 163;
pub const LOC_FOREST20: Loc = 164;
pub const LOC_FOREST21: Loc = 165;
pub const LOC_FOREST22: Loc = 166;
pub const LOC_LEDGE: Loc = 167;
pub const LOC_RESBOTTOM: Loc = 168;
pub const LOC_RESNORTH: Loc = 169;
pub const LOC_TREACHEROUS: Loc = 170;
pub const LOC_STEEP: Loc = 171;
pub const LOC_CLIFFBASE: Loc = 172;
pub const LOC_CLIFFACE: Loc = 173;
pub const LOC_FOOTSLIP: Loc = 174;
pub const LOC_CLIFFTOP: Loc = 175;
pub const LOC_CLIFFLEDGE: Loc = 176;
pub const LOC_REACHDEAD: Loc = 177;
pub const LOC_GRUESOME: Loc = 178;
pub const LOC_FOOF1: Loc = 179;
pub const LOC_FOOF2: Loc = 180;
pub const LOC_FOOF3: Loc = 181;
pub const LOC_FOOF4: Loc = 182;
pub const LOC_FOOF5: Loc = 183;
pub const LOC_FOOF6: Loc = 184;

// Object numbers (indexes into `OBJECTS`).
pub const NO_OBJECT: Obj = 0;
pub const KEYS: Obj = 1;
pub const LAMP: Obj = 2;
pub const GRATE: Obj = 3;
pub const CAGE: Obj = 4;
pub const ROD: Obj = 5;
pub const ROD2: Obj = 6;
pub const STEPS: Obj = 7;
pub const BIRD: Obj = 8;
pub const DOOR: Obj = 9;
pub const PILLOW: Obj = 10;
pub const SNAKE: Obj = 11;
pub const FISSURE: Obj = 12;
pub const OBJ_13: Obj = 13;
pub const CLAM: Obj = 14;
pub const OYSTER: Obj = 15;
pub const MAGAZINE: Obj = 16;
pub const DWARF: Obj = 17;
pub const KNIFE: Obj = 18;
pub const FOOD: Obj = 19;
pub const BOTTLE: Obj = 20;
pub const WATER: Obj = 21;
pub const OIL: Obj = 22;
pub const MIRROR: Obj = 23;
pub const PLANT: Obj = 24;
pub const PLANT2: Obj = 25;
pub const OBJ_26: Obj = 26;
pub const OBJ_27: Obj = 27;
pub const AXE: Obj = 28;
pub const OBJ_29: Obj = 29;
pub const OBJ_30: Obj = 30;
pub const DRAGON: Obj = 31;
pub const CHASM: Obj = 32;
pub const TROLL: Obj = 33;
pub const TROLL2: Obj = 34;
pub const BEAR: Obj = 35;
pub const MESSAG: Obj = 36;
pub const VOLCANO: Obj = 37;
pub const VEND: Obj = 38;
pub const BATTERY: Obj = 39;
pub const OBJ_40: Obj = 40;
pub const OGRE: Obj = 41;
pub const URN: Obj = 42;
pub const CAVITY: Obj = 43;
pub const BLOOD: Obj = 44;
pub const RESER: Obj = 45;
pub const OBJ_46: Obj = 46;
pub const OBJ_47: Obj = 47;
pub const OBJ_48: Obj = 48;
pub const SIGN: Obj = 49;
pub const NUGGET: Obj = 50;
pub const OBJ_51: Obj = 51;
pub const OBJ_52: Obj = 52;
pub const OBJ_53: Obj = 53;
pub const COINS: Obj = 54;
pub const CHEST: Obj = 55;
pub const EGGS: Obj = 56;
pub const TRIDENT: Obj = 57;
pub const VASE: Obj = 58;
pub const EMERALD: Obj = 59;
pub const PYRAMID: Obj = 60;
pub const PEARL: Obj = 61;
pub const RUG: Obj = 62;
pub const OBJ_63: Obj = 63;
pub const CHAIN: Obj = 64;
pub const RUBY: Obj = 65;
pub const JADE: Obj = 66;
pub const AMBER: Obj = 67;
pub const SAPPH: Obj = 68;
pub const OBJ_69: Obj = 69;

// Motion numbers (indexes into `MOTIONS`).
pub const MOT_0: Vocab = 0;
pub const HERE: Vocab = 1;
pub const MOT_2: Vocab = 2;
pub const ENTER: Vocab = 3;
pub const MOT_4: Vocab = 4;
pub const MOT_5: Vocab = 5;
pub const MOT_6: Vocab = 6;
pub const FORWARD: Vocab = 7;
pub const BACK: Vocab = 8;
pub const MOT_9: Vocab = 9;
pub const MOT_10: Vocab = 10;
pub const OUTSIDE: Vocab = 11;
pub const MOT_12: Vocab = 12;
pub const MOT_13: Vocab = 13;
pub const STREAM: Vocab = 14;
pub const MOT_15: Vocab = 15;
pub const MOT_16: Vocab = 16;
pub const CRAWL: Vocab = 17;
pub const MOT_18: Vocab = 18;
pub const INSIDE: Vocab = 19;
pub const MOT_20: Vocab = 20;
pub const NUL: Vocab = 21;
pub const MOT_22: Vocab = 22;
pub const MOT_23: Vocab = 23;
pub const MOT_24: Vocab = 24;
pub const MOT_25: Vocab = 25;
pub const MOT_26: Vocab = 26;
pub const MOT_27: Vocab = 27;
pub const MOT_28: Vocab = 28;
pub const UP: Vocab = 29;
pub const DOWN: Vocab = 30;
pub const MOT_31: Vocab = 31;
pub const MOT_32: Vocab = 32;
pub const MOT_33: Vocab = 33;
pub const MOT_34: Vocab = 34;
pub const MOT_35: Vocab = 35;
pub const LEFT: Vocab = 36;
pub const RIGHT: Vocab = 37;
pub const MOT_38: Vocab = 38;
pub const MOT_39: Vocab = 39;
pub const MOT_40: Vocab = 40;
pub const MOT_41: Vocab = 41;
pub const MOT_42: Vocab = 42;
pub const EAST: Vocab = 43;
pub const WEST: Vocab = 44;
pub const NORTH: Vocab = 45;
pub const SOUTH: Vocab = 46;
pub const NE: Vocab = 47;
pub const SE: Vocab = 48;
pub const SW: Vocab = 49;
pub const NW: Vocab = 50;
pub const MOT_51: Vocab = 51;
pub const MOT_52: Vocab = 52;
pub const MOT_53: Vocab = 53;
pub const MOT_54: Vocab = 54;
pub const MOT_55: Vocab = 55;
pub const MOT_56: Vocab = 56;
pub const LOOK: Vocab = 57;
pub const MOT_58: Vocab = 58;
pub const MOT_59: Vocab = 59;
pub const MOT_60: Vocab = 60;
pub const MOT_61: Vocab = 61;
pub const XYZZY: Vocab = 62;
pub const DEPRESSION: Vocab = 63;
pub const ENTRANCE: Vocab = 64;
pub const PLUGH: Vocab = 65;
pub const MOT_66: Vocab = 66;
pub const CAVE: Vocab = 67;
pub const CROSS: Vocab = 68;
pub const BEDQUILT: Vocab = 69;
pub const PLOVER: Vocab = 70;
pub const ORIENTAL: Vocab = 71;
pub const CAVERN: Vocab = 72;
pub const SHELLROOM: Vocab = 73;
pub const RESERVOIR: Vocab = 74;
pub const OFFICE: Vocab = 75;

// Action numbers (indexes into `ACTIONS`).
pub const ACT_NULL: Verb = 0;
pub const CARRY: Verb = 1;
pub const DROP: Verb = 2;
pub const SAY: Verb = 3;
pub const UNLOCK: Verb = 4;
pub const NOTHING: Verb = 5;
pub const LOCK: Verb = 6;
pub const LIGHT: Verb = 7;
pub const EXTINGUISH: Verb = 8;
pub const WAVE: Verb = 9;
pub const TAME: Verb = 10;
pub const GO: Verb = 11;
pub const ATTACK: Verb = 12;
pub const POUR: Verb = 13;
pub const EAT: Verb = 14;
pub const DRINK: Verb = 15;
pub const RUB: Verb = 16;
pub const THROW: Verb = 17;
pub const QUIT: Verb = 18;
pub const FIND: Verb = 19;
pub const INVENTORY: Verb = 20;
pub const FEED: Verb = 21;
pub const FILL: Verb = 22;
pub const BLAST: Verb = 23;
pub const SCORE: Verb = 24;
pub const FEE: Verb = 25;
pub const FIE: Verb = 26;
pub const FOE: Verb = 27;
pub const FOO: Verb = 28;
pub const FUM: Verb = 29;
pub const BRIEF: Verb = 30;
pub const READ: Verb = 31;
pub const BREAK: Verb = 32;
pub const WAKE: Verb = 33;
pub const SAVE: Verb = 34;
pub const RESUME: Verb = 35;
pub const FLY: Verb = 36;
pub const LISTEN: Verb = 37;
pub const PART: Verb = 38;
pub const SEED: Verb = 39;
pub const WASTE: Verb = 40;
pub const ACT_UNKNOWN: Verb = 41;
pub const THANKYOU: Verb = 42;
pub const INVALIDMAGIC: Verb = 43;
pub const HELP: Verb = 44;
pub const False: Verb = 45;
pub const TREE: Verb = 46;
pub const DIG: Verb = 47;
pub const LOST: Verb = 48;
pub const MIST: Verb = 49;
pub const FBOMB: Verb = 50;
pub const STOP: Verb = 51;
pub const INFO: Verb = 52;
pub const SWIM: Verb = 53;
pub const WIZARD: Verb = 54;
pub const YES: Verb = 55;
pub const NEWS: Verb = 56;
pub const ACT_VERSION: Verb = 57;


const STRING_ARRAY_LENGTHS: [[usize; 4]; 70] = [
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 2],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 1],
    [3, 6, 1, 1],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [2, 2, 1, 1],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 2, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 3],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 2],
    [3, 3, 1, 3],
    [3, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 3, 1, 3],
    [2, 1, 1, 2],
    [3, 3, 1, 3],
    [1, 1, 1, 1],
    [4, 1, 1, 4],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 2, 2],
    [2, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 3],
    [2, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 2],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 2, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 3],
    [2, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 1],
    [1, 1, 1, 1],
    [3, 1, 1, 1],
    [2, 1, 1, 1],
    [1, 1, 1, 1],
    [2, 1, 1, 1],
    [2, 1, 1, 1],
    [1, 1, 1, 1],
];

/// A table converted from its raw c2rust form on first use.
pub struct Table<T: 'static> {
    cell: OnceLock<Vec<T>>,
    build: fn() -> Vec<T>,
}

impl<T> Table<T> {
    const fn new(build: fn() -> Vec<T>) -> Self {
        Table { cell: OnceLock::new(), build }
    }
}

impl<T> Deref for Table<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.cell.get_or_init(self.build)
    }
}

pub static ARBITRARY_MESSAGES: Table<Option<&'static str>> = Table::new(build_messages);
pub static CLASSES: Table<Class> = Table::new(build_classes);
pub static TURN_THRESHOLDS: Table<TurnThreshold> = Table::new(build_turn_thresholds);
pub static LOCATIONS: Table<Location> = Table::new(build_locations);
pub static OBJECTS: Table<Object> = Table::new(build_objects);
pub static OBITUARIES: Table<Obituary> = Table::new(build_obituaries);
pub static HINTS: Table<Hint> = Table::new(build_hints);
pub static CONDITIONS: Table<i32> = Table::new(build_conditions);
pub static MOTIONS: Table<Motion> = Table::new(build_motions);
pub static ACTIONS: Table<Action> = Table::new(build_actions);
pub static TKEY: Table<usize> = Table::new(build_tkey);
pub static TRAVEL: Table<TravelOp> = Table::new(build_travel);

// The raw tables are never written, except that the unconverted main.rs ORs
// COND_FORCED bits into `conditions` at startup. Converted code never relies
// on those bits (it uses `advent::forced` instead), so it does not matter
// whether CONDITIONS is built before or after that happens.

fn text(p: *const c_char) -> Option<&'static str> {
    if p.is_null() {
        return None;
    }
    // SAFETY: every non-null string in the raw tables is a NUL-terminated
    // static byte-string literal.
    let s = unsafe { CStr::from_ptr(p) };
    Some(s.to_str().expect("dungeon text is ASCII"))
}

fn text_array(p: *const *const c_char, len: usize) -> &'static [Option<&'static str>] {
    if p.is_null() {
        return &[];
    }
    // SAFETY: `p` points at a static array of exactly `len` string pointers.
    let raw = unsafe { std::slice::from_raw_parts(p, len) };
    raw.iter().map(|&s| text(s)).collect::<Vec<_>>().leak()
}

fn words(g: raw::string_group_t) -> &'static [&'static str] {
    text_array(g.strs, g.n as usize)
        .iter()
        .map(|w| w.expect("vocabulary words are non-null"))
        .collect::<Vec<_>>()
        .leak()
}

fn build_messages() -> Vec<Option<&'static str>> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::arbitrary_messages) };
    t.iter().map(|&p| text(p)).collect()
}

fn build_classes() -> Vec<Class> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::classes) };
    t.iter()
        .map(|c| Class { threshold: c.threshold, message: text(c.message) })
        .collect()
}

fn build_turn_thresholds() -> Vec<TurnThreshold> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::turn_thresholds) };
    t.iter()
        .map(|t| TurnThreshold {
            threshold: t.threshold,
            point_loss: t.point_loss,
            message: text(t.message).unwrap(),
        })
        .collect()
}

fn build_locations() -> Vec<Location> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::locations) };
    t.iter()
        .map(|l| Location {
            description: Descriptions {
                small: text(l.description.small),
                big: text(l.description.big),
            },
            sound: l.sound as Vocab,
            loud: l.loud,
        })
        .collect()
}

fn build_objects() -> Vec<Object> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::objects) };
    t.iter()
        .zip(STRING_ARRAY_LENGTHS)
        .map(|(o, [nd, ns, nt, nc])| Object {
            words: words(o.words),
            inventory: text(o.inventory),
            plac: o.plac,
            fixd: o.fixd,
            is_treasure: o.is_treasure,
            descriptions: text_array(o.descriptions, nd),
            sounds: text_array(o.sounds, ns),
            texts: text_array(o.texts, nt),
            changes: text_array(o.changes, nc),
        })
        .collect()
}

fn build_obituaries() -> Vec<Obituary> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::obituaries) };
    t.iter()
        .map(|o| Obituary {
            query: text(o.query).unwrap(),
            yes_response: text(o.yes_response).unwrap(),
        })
        .collect()
}

fn build_hints() -> Vec<Hint> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::hints) };
    t.iter()
        .map(|h| Hint {
            number: h.number,
            turns: h.turns,
            penalty: h.penalty,
            question: text(h.question).unwrap(),
            hint: text(h.hint).unwrap(),
        })
        .collect()
}

fn build_conditions() -> Vec<i32> {
    // SAFETY: see the note above `text`; main.rs only writes this table
    // before entering the game loop, and never concurrently.
    let t = unsafe { &*addr_of!(raw::conditions) };
    t.iter().map(|&c| c as i32).collect()
}

fn build_motions() -> Vec<Motion> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::motions) };
    t.iter().map(|m| Motion { words: words(m.words) }).collect()
}

fn build_actions() -> Vec<Action> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::actions) };
    t.iter()
        .map(|a| Action {
            words: words(a.words),
            message: text(a.message),
            noaction: a.noaction,
        })
        .collect()
}

fn build_tkey() -> Vec<usize> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::tkey) };
    t.iter().map(|&k| k as usize).collect()
}

fn build_travel() -> Vec<TravelOp> {
    // SAFETY: read-only access to a table nothing writes.
    let t = unsafe { &*addr_of!(raw::travel) };
    t.iter()
        .map(|op| TravelOp {
            motion: op.motion as Vocab,
            condtype: match op.condtype {
                0 => CondType::Goto,
                1 => CondType::Pct,
                2 => CondType::Carry,
                3 => CondType::With,
                4 => CondType::Not,
                n => panic!("bad condtype {n}"),
            },
            condarg1: op.condarg1 as i32,
            condarg2: op.condarg2 as i32,
            desttype: match op.desttype {
                raw::dest_goto => DestType::Goto,
                raw::dest_special => DestType::Special,
                raw::dest_speak => DestType::Speak,
                n => panic!("bad desttype {n}"),
            },
            destval: op.destval as i32,
            nodwarves: op.nodwarves,
            stop: op.stop,
        })
        .collect()
}
