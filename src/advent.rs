//! Game state and definitions shared by every module (the Rust counterpart of
//! `advent.h`).

use std::fs::File;
use std::io::Write;

use super::dungeon::*;

// LCG PRNG parameters tested against Knuth vol. 2. by the original authors.
pub const LCG_A: i64 = 1093;
pub const LCG_C: i64 = 221587;
pub const LCG_M: i64 = 1048576;

pub const VERSION: &str = "1.9";

pub const LINESIZE: usize = 1024;
/// Number of significant characters in a token.
pub const TOKLEN: usize = 5;
/// Number of dwarves.
pub const NDWARVES: usize = 6;
/// The pirate is the last dwarf.
pub const PIRATE: usize = NDWARVES;
/// Alternate dwarf location.
pub const DALTLC: Loc = LOC_NUGGET;
/// Inventory limit (number of objects).
pub const INVLIMIT: i32 = 7;
/// Illegal object number.
pub const INTRANSITIVE: Obj = -1;
/// Base limit of turns.
pub const GAMELIMIT: Turn = 330;
/// Limit of turns for novice.
pub const NOVICELIMIT: Turn = 1000;
/// Late game starts at game.limit minus this.
pub const WARNTIME: Turn = 30;
/// Turns from first warning till blinding flash.
pub const FLASHTIME: Turn = 50;
/// Time left after closing.
pub const PANICTIME: Turn = 15;
/// Turn limit increment from batteries.
pub const BATTERYLIFE: Turn = 2500;
/// "Word not found" flag value for the vocab lookup functions.
pub const WORD_NOT_FOUND: Vocab = -1;
/// "Word empty" flag value for the vocab lookup functions.
pub const WORD_EMPTY: Vocab = 0;
/// Location of an object the player is toting.
pub const CARRIED: Loc = -1;

// Special object-state values; integers > 0 are object-specific.
/// "Not found" state of treasures.
pub const STATE_NOTFOUND: i32 = -1;
/// After discovered, before messed with.
pub const STATE_FOUND: i32 = 0;
/// State value common to all gemstones.
pub const STATE_IN_CAVITY: i32 = 1;

// Special fixed object-state values; integers > 0 are locations.
pub const IS_FIXED: Loc = -1;
pub const IS_FREE: Loc = 0;

/// Turn counter or threshold.
pub type Turn = i32;

/// The kind of finishing bonus the player is getting.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreBonus {
    None,
    Splatter,
    Defeat,
    Victory,
}

/// What the main loop should do after a command has been handled.
///
/// These were at one time FORTRAN line numbers. The values don't matter, but
/// perturb their order at your peril.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseCode {
    Terminate,
    Move,
    Top,
    ClearObj,
    CheckHint,
    Word2,
    Unknown,
    DwarfWake,
}

/// How the game is ending (or, for `ScoreGame`, just being scored).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    EndGame,
    QuitGame,
    ScoreGame,
}

/// Which of an object's message lists `pspeak` draws from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakType {
    /// The inventory line: what you can touch.
    Touch,
    /// The full description for the state the object is in.
    Look,
    /// The sound for the state the object is in.
    Hear,
    /// Text on the object.
    Study,
    /// The message for changing into a state.
    Change,
}

/// Internal errors that should never happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BugType {
    SpecialTravel500GtLGt300ExceedsGotoList,
    VocabularyTypeNOver1000NotBetween0And3,
    IntransitiveActionVerbExceedsGotoList,
    TransitiveActionVerbExceedsGotoList,
    ConditionalTravelEntryWithNoAlteration,
    LocationHasNoTravelEntries,
    HintNumberExceedsGotoList,
    SpeechpartNotTransitiveOrIntransitiveOrUnknown,
    ActionReturnedPhaseCodeBeyondEndOfSwitch,
}

impl BugType {
    /// The name the C version reported this bug under.
    pub fn name(self) -> &'static str {
        match self {
            BugType::SpecialTravel500GtLGt300ExceedsGotoList => {
                "SPECIAL_TRAVEL_500_GT_L_GT_300_EXCEEDS_GOTO_LIST"
            }
            BugType::VocabularyTypeNOver1000NotBetween0And3 => {
                "VOCABULARY_TYPE_N_OVER_1000_NOT_BETWEEN_0_AND_3"
            }
            BugType::IntransitiveActionVerbExceedsGotoList => {
                "INTRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST"
            }
            BugType::TransitiveActionVerbExceedsGotoList => {
                "TRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST"
            }
            BugType::ConditionalTravelEntryWithNoAlteration => {
                "CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION"
            }
            BugType::LocationHasNoTravelEntries => "LOCATION_HAS_NO_TRAVEL_ENTRIES",
            BugType::HintNumberExceedsGotoList => "HINT_NUMBER_EXCEEDS_GOTO_LIST",
            BugType::SpeechpartNotTransitiveOrIntransitiveOrUnknown => {
                "SPEECHPART_NOT_TRANSITIVE_OR_INTRANSITIVE_OR_UNKNOWN"
            }
            BugType::ActionReturnedPhaseCodeBeyondEndOfSwitch => {
                "ACTION_RETURNED_PHASE_CODE_BEYOND_END_OF_SWITCH"
            }
        }
    }
}

/// Whether a command's verb takes an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechPart {
    Unknown,
    Intransitive,
    Transitive,
}

/// Which vocabulary a word was found in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordType {
    NoWordType,
    Motion,
    Object,
    Action,
    Numeric,
}

/// How far a command has got through parsing and execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommandState {
    Empty,
    Raw,
    Tokenized,
    Given,
    Preprocessed,
    Processing,
    Executed,
}

/// One word of a command, as typed and as looked up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandWord {
    pub raw: String,
    pub id: Vocab,
    pub kind: WordType,
}

impl CommandWord {
    /// An empty command word.
    pub const fn new() -> Self {
        CommandWord {
            raw: String::new(),
            id: WORD_EMPTY,
            kind: WordType::NoWordType,
        }
    }
}

impl Default for CommandWord {
    fn default() -> Self {
        Self::new()
    }
}

/// A player command of up to two words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub part: SpeechPart,
    pub word: [CommandWord; 2],
    pub verb: Verb,
    pub obj: Obj,
    pub state: CommandState,
}

impl Command {
    /// An empty command.
    pub const fn new() -> Self {
        Command {
            part: SpeechPart::Unknown,
            word: [CommandWord::new(), CommandWord::new()],
            verb: ACT_NULL,
            obj: NO_OBJECT,
            state: CommandState::Empty,
        }
    }
}

impl Default for Command {
    fn default() -> Self {
        Self::new()
    }
}

/// True if location `loc` has condition bit `bit` set.
pub fn cndbit(loc: Loc, bit: i32) -> bool {
    CONDITIONS[loc as usize] & (1 << bit) != 0
}

/// True if `loc` is part of the forest.
pub fn forest(loc: Loc) -> bool {
    cndbit(loc, COND_FOREST)
}

/// True if `loc` is not in the cave.
pub fn outside(loc: Loc) -> bool {
    cndbit(loc, COND_ABOVE) || forest(loc)
}

/// True if `loc` is in the cave or the building at the start of the game.
pub fn inside(loc: Loc) -> bool {
    !outside(loc) || loc == LOC_BUILDING
}

/// True if `loc` is in the Hall of Mists or deeper.
pub fn indeep(loc: Loc) -> bool {
    loc >= LOC_MISTHALL && !outside(loc)
}

/// True if `loc` moves the player on without asking for input: its first
/// travel entry is unconditional.
pub fn forced(loc: Loc) -> bool {
    loc != LOC_NOWHERE
        && LOCATIONS[loc as usize].description.big.is_some()
        && TRAVEL[TKEY[loc as usize]].terminates()
}

/// The liquid (if any) at `loc`.
pub fn liqloc(loc: Loc) -> Obj {
    if !cndbit(loc, COND_FLUID) {
        NO_OBJECT
    } else if cndbit(loc, COND_OILY) {
        OIL
    } else {
        WATER
    }
}

/// True if `obj` is a gemstone.
pub fn gstone(obj: Obj) -> bool {
    matches!(obj, EMERALD | RUBY | AMBER | SAPPH)
}

// Array sizes for per-location, per-object and per-dwarf state. Slot 0 is
// unused, matching the 1-based numbering of the dungeon tables.
const LOCATION_SLOTS: usize = NLOCATIONS as usize + 1;
const OBJECT_SLOTS: usize = NOBJECTS as usize + 1;
const DWARF_SLOTS: usize = NDWARVES + 1;
/// Object-list links have one entry per object end: `obj` and `obj + NOBJECTS`.
const LINK_SLOTS: usize = NOBJECTS as usize * 2 + 1;

/// The complete state of a game in progress.
///
/// Everything except `settings` is saved by the suspend command.
#[derive(Debug)]
pub struct Game {
    pub lcg_x: i32,
    /// How often to print long descriptions.
    pub abbnum: i32,
    /// What kind of finishing bonus we are getting.
    pub bonus: ScoreBonus,
    /// Pirate chest location.
    pub chloc: Loc,
    /// Pirate chest alternate location.
    pub chloc2: Loc,
    /// Turns from finding last treasure to close.
    pub clock1: Turn,
    /// Turns from warning till blinding flash.
    pub clock2: Turn,
    /// Has player read the clue in the endgame?
    pub clshnt: bool,
    /// Whether we're all the way closed.
    pub closed: bool,
    /// Whether it's closing time yet.
    pub closng: bool,
    /// Has player been warned about lamp going dim?
    pub lmwarn: bool,
    /// Asked for instructions at start-up?
    pub novice: bool,
    /// Has player found out they're trapped?
    pub panic: bool,
    /// Whether the location being left was dark.
    pub wzdark: bool,
    /// Has player drunk of dragon's blood?
    pub blooded: bool,
    /// Minimum value for conditions[loc] if loc has any hints.
    pub conds: i32,
    /// Level of detail in descriptions.
    pub detail: i32,
    /// Level of activation of dwarves:
    /// 0 no dwarf stuff yet (wait until reaches Hall Of Mists);
    /// 1 reached Hall Of Mists, but hasn't met first dwarf;
    /// 2 met first dwarf, others start moving, no knives thrown yet;
    /// 3 a knife has been thrown (first set always misses);
    /// 3+ dwarves are mad (increases their accuracy).
    pub dflag: i32,
    /// Dwarves killed.
    pub dkill: i32,
    /// Total dwarves (including pirate) in loc.
    pub dtotal: i32,
    /// Progress in saying "FEE FIE FOE FOO": the last word said in order.
    pub foobar: Vocab,
    /// Number of objects being carried.
    pub holdng: i32,
    /// Uses of "go" instead of a direction.
    pub igo: i32,
    /// Times "west" was said instead of "w".
    pub iwest: i32,
    /// Knife location; LOC_NOWHERE if none, -1 after caveat.
    pub knfloc: Loc,
    /// Lifetime of lamp.
    pub limit: Turn,
    /// Where player is now.
    pub loc: Loc,
    /// Where player is going.
    pub newloc: Loc,
    /// Number of times killed so far.
    pub numdie: Turn,
    /// Where player was.
    pub oldloc: Loc,
    /// Where player was two moves ago.
    pub oldlc2: Loc,
    /// Last object player handled.
    pub oldobj: Obj,
    /// Point penalty for saves.
    pub saved: i32,
    /// Count of treasures gained.
    pub tally: i32,
    /// Current threshold for endgame scoring tier.
    pub thresh: i32,
    /// Not used; kept for save-file compatibility.
    pub trndex: Turn,
    /// Points lost so far due to turns used.
    pub trnluz: Turn,
    /// Counts commands given (ignores yes/no).
    pub turns: Turn,
    /// Randomly generated magic word from bird.
    pub zzword: String,
    /// Visits to each location; the long description is shown when this
    /// is a multiple of `abbnum`.
    pub abbrev: [i32; LOCATION_SLOTS],
    /// Head of object linked list per location.
    pub atloc: [Obj; LOCATION_SLOTS],
    /// True if dwarf has seen player.
    pub dseen: [bool; DWARF_SLOTS],
    /// Location of dwarves, initially hard-wired in.
    pub dloc: [Loc; DWARF_SLOTS],
    /// Prior location of each dwarf, initially garbage.
    pub odloc: [Loc; DWARF_SLOTS],
    /// Fixed location of object (if not IS_FREE).
    pub fixed: [Loc; OBJECT_SLOTS],
    /// Object-list links.
    pub link: [Obj; LINK_SLOTS],
    /// Location of object.
    pub place: [Loc; OBJECT_SLOTS],
    /// hinted[i] is true iff hint i has been used.
    pub hinted: [bool; NHINTS],
    /// hintlc[i] is how long the player has been at a location with cond bit i.
    pub hintlc: [Turn; NHINTS],
    /// Object state array.
    pub prop: [i32; OBJECT_SLOTS],
    /// How the program was invoked; not part of a saved game.
    pub settings: Settings,
}

impl Game {
    /// The state of a game that has not been initialised yet.
    pub const fn new() -> Self {
        Game {
            lcg_x: 0,
            abbnum: 5,
            bonus: ScoreBonus::None,
            // The pirate's chest is at chloc; chloc2 is the dead end in the
            // other maze.
            chloc: LOC_DEADEND12,
            chloc2: LOC_DEADEND13,
            clock1: WARNTIME,
            clock2: FLASHTIME,
            clshnt: false,
            closed: false,
            closng: false,
            lmwarn: false,
            novice: false,
            panic: false,
            wzdark: false,
            blooded: false,
            conds: 0,
            detail: 0,
            dflag: 0,
            dkill: 0,
            dtotal: 0,
            foobar: WORD_EMPTY,
            holdng: 0,
            igo: 0,
            iwest: 0,
            knfloc: LOC_NOWHERE,
            limit: GAMELIMIT,
            loc: LOC_START,
            newloc: LOC_START,
            numdie: 0,
            oldloc: LOC_NOWHERE,
            oldlc2: LOC_NOWHERE,
            oldobj: NO_OBJECT,
            saved: 0,
            tally: 0,
            thresh: 0,
            trndex: 0,
            trnluz: 0,
            turns: 0,
            zzword: String::new(),
            abbrev: [0; LOCATION_SLOTS],
            atloc: [NO_OBJECT; LOCATION_SLOTS],
            dseen: [false; DWARF_SLOTS],
            // The sixth dwarf is the pirate. He always starts at his chest's
            // eventual location inside the maze.
            dloc: [
                LOC_NOWHERE,
                LOC_KINGHALL,
                LOC_WESTBANK,
                LOC_Y2,
                LOC_ALIKE3,
                LOC_COMPLEX,
                LOC_DEADEND12,
            ],
            odloc: [LOC_NOWHERE; DWARF_SLOTS],
            fixed: [IS_FREE; OBJECT_SLOTS],
            link: [NO_OBJECT; LINK_SLOTS],
            place: [LOC_NOWHERE; OBJECT_SLOTS],
            hinted: [false; NHINTS],
            hintlc: [0; NHINTS],
            prop: [STATE_FOUND; OBJECT_SLOTS],
            settings: Settings::new(),
        }
    }

    /// True if the player is carrying `obj`.
    pub fn toting(&self, obj: Obj) -> bool {
        self.place[obj as usize] == CARRIED
    }

    /// True if `obj` (or either end of a two-placed object) is here.
    pub fn at(&self, obj: Obj) -> bool {
        self.place[obj as usize] == self.loc || self.fixed[obj as usize] == self.loc
    }

    /// True if `obj` is here or being carried.
    pub fn here(&self, obj: Obj) -> bool {
        self.at(obj) || self.toting(obj)
    }

    /// The liquid in the bottle, if any.
    pub fn liquid(&self) -> Obj {
        match self.prop[BOTTLE as usize] {
            WATER_BOTTLE => WATER,
            OIL_BOTTLE => OIL,
            _ => NO_OBJECT,
        }
    }

    /// True if the player's location is dark.
    pub fn dark(&self) -> bool {
        !cndbit(self.loc, COND_LIT) && (self.prop[LAMP as usize] == LAMP_DARK || !self.here(LAMP))
    }

    /// The state of `obj` mapped to a negative range, where the object
    /// cannot be picked up but the value can be recovered later. Avoids
    /// colliding with -1, which has its own meaning.
    pub fn stashed(&self, obj: Obj) -> i32 {
        -1 - self.prop[obj as usize]
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

/// Application settings: not part of the game state proper, and not saved.
#[derive(Debug)]
pub struct Settings {
    /// Log file recording the seed and the player's input, if any.
    pub logfp: Option<File>,
    /// Emulate the original game's behaviour more closely.
    pub oldstyle: bool,
    /// Whether to show a "> " prompt before reading input.
    pub prompt: bool,
}

impl Settings {
    /// The settings used when no command-line options are given.
    pub const fn new() -> Self {
        Settings {
            logfp: None,
            oldstyle: false,
            prompt: true,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

/// Flush standard output and end the process.
pub fn exit(code: i32) -> ! {
    let _ = std::io::stdout().flush();
    std::process::exit(code)
}
