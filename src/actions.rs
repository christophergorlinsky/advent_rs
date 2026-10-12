extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    static locations: [location_t; 0];
    static objects: [object_t; 0];
    static mut arbitrary_messages: [*const ::core::ffi::c_char; 0];
    static mut conditions: [::core::ffi::c_long; 0];
    static actions: [action_t; 0];
    static mut game: game_t;
    fn speak(_: *const ::core::ffi::c_char, ...);
    fn sspeak(msg: ::core::ffi::c_int, ...);
    fn pspeak(_: vocab_t, _: speaktype, _: bool, _: ::core::ffi::c_int, ...);
    fn rspeak(_: vocab_t, ...);
    fn silent_yes() -> bool;
    fn yes(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> bool;
    fn juggle(_: obj_t);
    #[link_name = "move"]
    fn move_0(_: obj_t, _: loc_t);
    fn carry(_: obj_t, _: loc_t);
    #[link_name = "drop"]
    fn drop_0(_: obj_t, _: loc_t);
    fn atdwrf(_: loc_t) -> ::core::ffi::c_int;
    fn tstbit(_: ::core::ffi::c_int, _: ::core::ffi::c_int) -> bool;
    fn set_seed(_: int32_t);
    fn randrange(_: int32_t) -> int32_t;
    fn score(_: termination) -> ::core::ffi::c_int;
    fn terminate(_: termination) -> !;
    fn suspend() -> ::core::ffi::c_int;
    fn resume() -> ::core::ffi::c_int;
    fn state_change(_: obj_t, _: ::core::ffi::c_int);
    fn bug(_: bugtype, _: *const ::core::ffi::c_char) -> !;
}
pub type __int32_t = i32;
pub type int32_t = __int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct string_group_t {
    pub strs: *mut *const ::core::ffi::c_char,
    pub n: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct object_t {
    pub words: string_group_t,
    pub inventory: *const ::core::ffi::c_char,
    pub plac: ::core::ffi::c_int,
    pub fixd: ::core::ffi::c_int,
    pub is_treasure: bool,
    pub descriptions: *mut *const ::core::ffi::c_char,
    pub sounds: *mut *const ::core::ffi::c_char,
    pub texts: *mut *const ::core::ffi::c_char,
    pub changes: *mut *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct descriptions_t {
    pub small: *const ::core::ffi::c_char,
    pub big: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct location_t {
    pub description: descriptions_t,
    pub sound: ::core::ffi::c_long,
    pub loud: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct action_t {
    pub words: string_group_t,
    pub message: *const ::core::ffi::c_char,
    pub noaction: bool,
}
pub type arbitrary_messages_refs = ::core::ffi::c_uint;
pub const NUMERIC_REQUIRED: arbitrary_messages_refs = 208;
pub const GO_UNNEEDED: arbitrary_messages_refs = 207;
pub const TWIST_TURN: arbitrary_messages_refs = 206;
pub const VERSION_SKEW: arbitrary_messages_refs = 205;
pub const RESUME_ABANDON: arbitrary_messages_refs = 204;
pub const RESUME_HELP: arbitrary_messages_refs = 203;
pub const OFF_SCALE: arbitrary_messages_refs = 202;
pub const NO_HIGHER: arbitrary_messages_refs = 201;
pub const NEXT_HIGHER: arbitrary_messages_refs = 200;
pub const TOTAL_SCORE: arbitrary_messages_refs = 199;
pub const HINT_COST: arbitrary_messages_refs = 198;
pub const SUSPEND_WARNING: arbitrary_messages_refs = 197;
pub const GARNERED_POINTS: arbitrary_messages_refs = 196;
pub const OKEY_DOKEY: arbitrary_messages_refs = 195;
pub const DO_WHAT: arbitrary_messages_refs = 194;
pub const NO_SEE: arbitrary_messages_refs = 193;
pub const WHAT_DO: arbitrary_messages_refs = 192;
pub const DONT_KNOW: arbitrary_messages_refs = 191;
pub const NONE_HIT: arbitrary_messages_refs = 190;
pub const ONE_HIT: arbitrary_messages_refs = 189;
pub const MULTIPLE_HITS: arbitrary_messages_refs = 188;
pub const THROWN_KNIVES: arbitrary_messages_refs = 187;
pub const WATERS_CRASHING: arbitrary_messages_refs = 186;
pub const FOREST_QUERY: arbitrary_messages_refs = 185;
pub const UPSTREAM_DOWNSTREAM: arbitrary_messages_refs = 184;
pub const TOOK_LONG: arbitrary_messages_refs = 183;
pub const NOT_BRIGHT: arbitrary_messages_refs = 182;
pub const FEW_DROPS: arbitrary_messages_refs = 181;
pub const BIRD_CRAP: arbitrary_messages_refs = 180;
pub const TOTAL_ROAR: arbitrary_messages_refs = 179;
pub const LOUD_ROAR: arbitrary_messages_refs = 178;
pub const DULL_RUMBLING: arbitrary_messages_refs = 177;
pub const SNAKES_HISSING: arbitrary_messages_refs = 176;
pub const MURMURING_SNORING: arbitrary_messages_refs = 175;
pub const NO_MEANING: arbitrary_messages_refs = 174;
pub const STREAM_SPLASHES: arbitrary_messages_refs = 173;
pub const WIND_WHISTLES: arbitrary_messages_refs = 172;
pub const STREAM_GURGLES: arbitrary_messages_refs = 171;
pub const ALL_SILENT: arbitrary_messages_refs = 170;
pub const RUG_RETURNS: arbitrary_messages_refs = 169;
pub const RUG_GOES: arbitrary_messages_refs = 168;
pub const FLAP_ARMS: arbitrary_messages_refs = 167;
pub const RUG_NOTHING2: arbitrary_messages_refs = 166;
pub const RUG_NOTHING1: arbitrary_messages_refs = 165;
pub const RUG_HOVERS: arbitrary_messages_refs = 164;
pub const RUG_SETTLES: arbitrary_messages_refs = 163;
pub const RUG_WIGGLES: arbitrary_messages_refs = 162;
pub const RUG_RISES: arbitrary_messages_refs = 161;
pub const GEM_FITS: arbitrary_messages_refs = 160;
pub const DOUGHNUT_HOLES: arbitrary_messages_refs = 159;
pub const URN_GENIES: arbitrary_messages_refs = 158;
pub const URN_NOBUDGE: arbitrary_messages_refs = 157;
pub const URN_NOPOUR: arbitrary_messages_refs = 156;
pub const FULL_URN: arbitrary_messages_refs = 155;
pub const OIL_URN: arbitrary_messages_refs = 154;
pub const WATER_URN: arbitrary_messages_refs = 153;
pub const NECKLACE_FLY: arbitrary_messages_refs = 152;
pub const CAGE_FLY: arbitrary_messages_refs = 151;
pub const FREE_FLY: arbitrary_messages_refs = 150;
pub const OGRE_PANIC2: arbitrary_messages_refs = 149;
pub const OGRE_PANIC1: arbitrary_messages_refs = 148;
pub const OGRE_DODGE: arbitrary_messages_refs = 147;
pub const OGRE_FULL: arbitrary_messages_refs = 146;
pub const THIS_ACCEPTABLE: arbitrary_messages_refs = 145;
pub const PROD_DWARF: arbitrary_messages_refs = 144;
pub const HAND_PASSTHROUGH: arbitrary_messages_refs = 143;
pub const DONT_UNDERSTAND: arbitrary_messages_refs = 142;
pub const WAYOUT_CLUE: arbitrary_messages_refs = 141;
pub const CLUE_QUERY: arbitrary_messages_refs = 140;
pub const REMOVE_MESSAGE: arbitrary_messages_refs = 139;
pub const MISSING_BATTERIES: arbitrary_messages_refs = 138;
pub const REPLACE_BATTERIES: arbitrary_messages_refs = 137;
pub const GET_BATTERIES: arbitrary_messages_refs = 136;
pub const PIRATE_SPOTTED: arbitrary_messages_refs = 135;
pub const PLEASE_ANSWER: arbitrary_messages_refs = 134;
pub const LAMP_OUT: arbitrary_messages_refs = 133;
pub const LAMP_DIM: arbitrary_messages_refs = 132;
pub const TROLL_VICES: arbitrary_messages_refs = 131;
pub const WANT_HINT: arbitrary_messages_refs = 130;
pub const NO_LOCKSITE: arbitrary_messages_refs = 129;
pub const CHAIN_LOCKED: arbitrary_messages_refs = 128;
pub const CHAIN_UNLOCKED: arbitrary_messages_refs = 127;
pub const STILL_LOCKED: arbitrary_messages_refs = 126;
pub const BEAR_CHAINED: arbitrary_messages_refs = 125;
pub const ALREADY_DEAD: arbitrary_messages_refs = 124;
pub const BEAR_CONFUSED: arbitrary_messages_refs = 123;
pub const BEAR_HANDS: arbitrary_messages_refs = 122;
pub const BRIDGE_GONE: arbitrary_messages_refs = 121;
pub const TROLL_BLOCKS: arbitrary_messages_refs = 120;
pub const TROLL_SATISFIED: arbitrary_messages_refs = 119;
pub const TROLL_RETURNS: arbitrary_messages_refs = 118;
pub const ROCKY_TROLL: arbitrary_messages_refs = 117;
pub const BRIEF_CONFIRM: arbitrary_messages_refs = 116;
pub const BIRD_BURNT: arbitrary_messages_refs = 115;
pub const NASTY_DRAGON: arbitrary_messages_refs = 114;
pub const DRAGON_SCALES: arbitrary_messages_refs = 113;
pub const WELL_POINTLESS: arbitrary_messages_refs = 112;
pub const START_OVER: arbitrary_messages_refs = 111;
pub const SHELL_IMPERVIOUS: arbitrary_messages_refs = 110;
pub const DWARF_SMOKE: arbitrary_messages_refs = 109;
pub const TOO_FAR: arbitrary_messages_refs = 108;
pub const NOT_KNOWHOW: arbitrary_messages_refs = 107;
pub const BEYOND_POWER: arbitrary_messages_refs = 106;
pub const SHATTER_VASE: arbitrary_messages_refs = 105;
pub const FILL_INVALID: arbitrary_messages_refs = 104;
pub const WITHOUT_SUSPENDS: arbitrary_messages_refs = 103;
pub const TAME_BEAR: arbitrary_messages_refs = 102;
pub const NOT_CONNECTED: arbitrary_messages_refs = 101;
pub const NEEDED_NEARBY: arbitrary_messages_refs = 100;
pub const UNHAPPY_BIRD: arbitrary_messages_refs = 99;
pub const DWARVES_AWAKEN: arbitrary_messages_refs = 98;
pub const SPLATTER_MESSAGE: arbitrary_messages_refs = 97;
pub const DEFEAT_MESSAGE: arbitrary_messages_refs = 96;
pub const VICTORY_MESSAGE: arbitrary_messages_refs = 95;
pub const CAVE_CLOSED: arbitrary_messages_refs = 94;
pub const DEATH_CLOSING: arbitrary_messages_refs = 93;
pub const EXIT_CLOSED: arbitrary_messages_refs = 92;
pub const CAVE_CLOSING: arbitrary_messages_refs = 91;
pub const PIRATE_POUNCES: arbitrary_messages_refs = 90;
pub const PIRATE_RUSTLES: arbitrary_messages_refs = 89;
pub const WAY_BLOCKED: arbitrary_messages_refs = 88;
pub const OYSTER_OPENS: arbitrary_messages_refs = 87;
pub const PEARL_FALLS: arbitrary_messages_refs = 86;
pub const OYSTER_OPENER: arbitrary_messages_refs = 85;
pub const CLAM_OPENER: arbitrary_messages_refs = 84;
pub const DROP_OYSTER: arbitrary_messages_refs = 83;
pub const OYSTER_BLOCKER: arbitrary_messages_refs = 82;
pub const CLAM_BLOCKER: arbitrary_messages_refs = 81;
pub const MUST_DROP: arbitrary_messages_refs = 80;
pub const KNIVES_VANISH: arbitrary_messages_refs = 79;
pub const DEEP_ROOTS: arbitrary_messages_refs = 78;
pub const SHAKING_LEAVES: arbitrary_messages_refs = 77;
pub const RUSTY_DOOR: arbitrary_messages_refs = 76;
pub const RIDICULOUS_ATTEMPT: arbitrary_messages_refs = 75;
pub const NO_LIQUID: arbitrary_messages_refs = 74;
pub const BOTTLE_FULL: arbitrary_messages_refs = 73;
pub const NO_CONTAINER: arbitrary_messages_refs = 72;
pub const REALLY_MAD: arbitrary_messages_refs = 71;
pub const NOTHING_EDIBLE: arbitrary_messages_refs = 70;
pub const BIRD_DEVOURED: arbitrary_messages_refs = 69;
pub const BIRD_PINING: arbitrary_messages_refs = 68;
pub const NOW_HOLDING: arbitrary_messages_refs = 67;
pub const NO_CARRY: arbitrary_messages_refs = 66;
pub const NO_CROSS: arbitrary_messages_refs = 65;
pub const CROSS_BRIDGE: arbitrary_messages_refs = 64;
pub const DONT_FIT: arbitrary_messages_refs = 63;
pub const YOU_HAVEIT: arbitrary_messages_refs = 62;
pub const GRATE_NOWAY: arbitrary_messages_refs = 61;
pub const CARRY_LIMIT: arbitrary_messages_refs = 60;
pub const FORGOT_PATH: arbitrary_messages_refs = 59;
pub const WHICH_WAY: arbitrary_messages_refs = 58;
pub const CANT_POUR: arbitrary_messages_refs = 57;
pub const GROUND_WET: arbitrary_messages_refs = 56;
pub const PECULIAR_NOTHING: arbitrary_messages_refs = 55;
pub const THANKS_DELICIOUS: arbitrary_messages_refs = 54;
pub const LOST_APPETITE: arbitrary_messages_refs = 53;
pub const FEET_WET: arbitrary_messages_refs = 52;
pub const REQUIRES_DYNAMITE: arbitrary_messages_refs = 51;
pub const WELCOME_YOU: arbitrary_messages_refs = 50;
pub const HUH_MAN: arbitrary_messages_refs = 49;
pub const OGRE_SNARL: arbitrary_messages_refs = 48;
pub const NEARBY: arbitrary_messages_refs = 47;
pub const NEED_DETAIL: arbitrary_messages_refs = 46;
pub const FOLLOW_STREAM: arbitrary_messages_refs = 45;
pub const FUTILE_CRAWL: arbitrary_messages_refs = 44;
pub const CANNOT_UNLOCK: arbitrary_messages_refs = 43;
pub const OK_MAN: arbitrary_messages_refs = 42;
pub const TWO_WORDS: arbitrary_messages_refs = 41;
pub const BAD_DIRECTION: arbitrary_messages_refs = 40;
pub const BARE_HANDS_QUERY: arbitrary_messages_refs = 39;
pub const DWARF_DODGES: arbitrary_messages_refs = 38;
pub const KILLED_DWARF: arbitrary_messages_refs = 37;
pub const SNAKE_WARNING: arbitrary_messages_refs = 36;
pub const BIRD_DEAD: arbitrary_messages_refs = 35;
pub const NO_TARGET: arbitrary_messages_refs = 34;
pub const WHERE_QUERY: arbitrary_messages_refs = 33;
pub const NOTHING_HAPPENS: arbitrary_messages_refs = 32;
pub const BEAR_BLOCKS: arbitrary_messages_refs = 31;
pub const ALREADY_UNLOCKED: arbitrary_messages_refs = 30;
pub const ALREADY_LOCKED: arbitrary_messages_refs = 29;
pub const NOT_LOCKABLE: arbitrary_messages_refs = 28;
pub const NO_LOCK: arbitrary_messages_refs = 27;
pub const NO_KEYS: arbitrary_messages_refs = 26;
pub const BIRD_ATTACKS: arbitrary_messages_refs = 25;
pub const ARENT_CARRYING: arbitrary_messages_refs = 24;
pub const NOTHING_LOCKED: arbitrary_messages_refs = 23;
pub const CANNOT_CARRY: arbitrary_messages_refs = 22;
pub const BIRD_EVADES: arbitrary_messages_refs = 21;
pub const YOU_JOKING: arbitrary_messages_refs = 20;
pub const ALREADY_CARRYING: arbitrary_messages_refs = 19;
pub const PIT_FALL: arbitrary_messages_refs = 18;
pub const REALLY_QUIT: arbitrary_messages_refs = 17;
pub const W_IS_WEST: arbitrary_messages_refs = 16;
pub const PITCH_DARK: arbitrary_messages_refs = 15;
pub const NO_MORE_DETAIL: arbitrary_messages_refs = 14;
pub const AM_GAME: arbitrary_messages_refs = 13;
pub const CANT_APPLY: arbitrary_messages_refs = 12;
pub const NO_INOUT_HERE: arbitrary_messages_refs = 11;
pub const UNSURE_FACING: arbitrary_messages_refs = 10;
pub const MISSES_YOU: arbitrary_messages_refs = 9;
pub const GETS_YOU: arbitrary_messages_refs = 8;
pub const SAYS_PLUGH: arbitrary_messages_refs = 7;
pub const KNIFE_THROWN: arbitrary_messages_refs = 6;
pub const DWARF_SINGLE: arbitrary_messages_refs = 5;
pub const DWARF_PACK: arbitrary_messages_refs = 4;
pub const DWARF_RAN: arbitrary_messages_refs = 3;
pub const DWARF_BLOCK: arbitrary_messages_refs = 2;
pub const CAVE_NEARBY: arbitrary_messages_refs = 1;
pub const NO_MESSAGE: arbitrary_messages_refs = 0;
pub type locations_refs = ::core::ffi::c_uint;
pub const LOC_FOOF6: locations_refs = 184;
pub const LOC_FOOF5: locations_refs = 183;
pub const LOC_FOOF4: locations_refs = 182;
pub const LOC_FOOF3: locations_refs = 181;
pub const LOC_FOOF2: locations_refs = 180;
pub const LOC_FOOF1: locations_refs = 179;
pub const LOC_GRUESOME: locations_refs = 178;
pub const LOC_REACHDEAD: locations_refs = 177;
pub const LOC_CLIFFLEDGE: locations_refs = 176;
pub const LOC_CLIFFTOP: locations_refs = 175;
pub const LOC_FOOTSLIP: locations_refs = 174;
pub const LOC_CLIFFACE: locations_refs = 173;
pub const LOC_CLIFFBASE: locations_refs = 172;
pub const LOC_STEEP: locations_refs = 171;
pub const LOC_TREACHEROUS: locations_refs = 170;
pub const LOC_RESNORTH: locations_refs = 169;
pub const LOC_RESBOTTOM: locations_refs = 168;
pub const LOC_LEDGE: locations_refs = 167;
pub const LOC_FOREST22: locations_refs = 166;
pub const LOC_FOREST21: locations_refs = 165;
pub const LOC_FOREST20: locations_refs = 164;
pub const LOC_FOREST19: locations_refs = 163;
pub const LOC_FOREST18: locations_refs = 162;
pub const LOC_FOREST17: locations_refs = 161;
pub const LOC_FOREST16: locations_refs = 160;
pub const LOC_FOREST15: locations_refs = 159;
pub const LOC_FOREST14: locations_refs = 158;
pub const LOC_FOREST13: locations_refs = 157;
pub const LOC_FOREST12: locations_refs = 156;
pub const LOC_FOREST11: locations_refs = 155;
pub const LOC_FOREST10: locations_refs = 154;
pub const LOC_FOREST9: locations_refs = 153;
pub const LOC_FOREST8: locations_refs = 152;
pub const LOC_FOREST7: locations_refs = 151;
pub const LOC_FOREST6: locations_refs = 150;
pub const LOC_FOREST5: locations_refs = 149;
pub const LOC_FOREST4: locations_refs = 148;
pub const LOC_FOREST3: locations_refs = 147;
pub const LOC_FOREST2: locations_refs = 146;
pub const LOC_FOREST1: locations_refs = 145;
pub const LOC_STOREROOM: locations_refs = 144;
pub const LOC_LARGE: locations_refs = 143;
pub const LOC_BADDIRECTION: locations_refs = 142;
pub const LOC_ROUGHHEWN: locations_refs = 141;
pub const LOC_DEADEND13: locations_refs = 140;
pub const LOC_DIFFERENT11: locations_refs = 139;
pub const LOC_DIFFERENT10: locations_refs = 138;
pub const LOC_DIFFERENT9: locations_refs = 137;
pub const LOC_DIFFERENT8: locations_refs = 136;
pub const LOC_DIFFERENT7: locations_refs = 135;
pub const LOC_DIFFERENT6: locations_refs = 134;
pub const LOC_DIFFERENT5: locations_refs = 133;
pub const LOC_DIFFERENT4: locations_refs = 132;
pub const LOC_DIFFERENT3: locations_refs = 131;
pub const LOC_BARRENROOM: locations_refs = 130;
pub const LOC_BARRENFRONT: locations_refs = 129;
pub const LOC_LIMESTONE: locations_refs = 128;
pub const LOC_BOULDERS2: locations_refs = 127;
pub const LOC_BREATHTAKING: locations_refs = 126;
pub const LOC_WARMWALLS: locations_refs = 125;
pub const LOC_FORK: locations_refs = 124;
pub const LOC_CORRIDOR: locations_refs = 123;
pub const LOC_NECHASM: locations_refs = 122;
pub const LOC_SECRET6: locations_refs = 121;
pub const LOC_SECRET5: locations_refs = 120;
pub const LOC_SECRET4: locations_refs = 119;
pub const LOC_WINDING: locations_refs = 118;
pub const LOC_SWCHASM: locations_refs = 117;
pub const LOC_SW: locations_refs = 116;
pub const LOC_NE: locations_refs = 115;
pub const LOC_DEADEND12: locations_refs = 114;
pub const LOC_RESERVOIR: locations_refs = 113;
pub const LOC_DIFFERENT2: locations_refs = 112;
pub const LOC_TOPSTALACTITE: locations_refs = 111;
pub const LOC_WINDOW2: locations_refs = 110;
pub const LOC_MIRRORCANYON: locations_refs = 109;
pub const LOC_WITTSEND: locations_refs = 108;
pub const LOC_DIFFERENT1: locations_refs = 107;
pub const LOC_ANTEROOM: locations_refs = 106;
pub const LOC_CULDESAC: locations_refs = 105;
pub const LOC_SLOPING1: locations_refs = 104;
pub const LOC_SHELLROOM: locations_refs = 103;
pub const LOC_ARCHED: locations_refs = 102;
pub const LOC_DARKROOM: locations_refs = 101;
pub const LOC_PLOVER: locations_refs = 100;
pub const LOC_ALCOVE: locations_refs = 99;
pub const LOC_MISTY: locations_refs = 98;
pub const LOC_ORIENTAL: locations_refs = 97;
pub const LOC_SOFTROOM: locations_refs = 96;
pub const LOC_WATERFALL: locations_refs = 95;
pub const LOC_IMMENSE: locations_refs = 94;
pub const LOC_CAVEIN: locations_refs = 93;
pub const LOC_GIANTROOM: locations_refs = 92;
pub const LOC_INCLINE: locations_refs = 91;
pub const LOC_PLANTTOP: locations_refs = 90;
pub const LOC_NOCLIMB: locations_refs = 89;
pub const LOC_NARROW: locations_refs = 88;
pub const LOC_ALIKE14: locations_refs = 87;
pub const LOC_DEADEND11: locations_refs = 86;
pub const LOC_DEADEND10: locations_refs = 85;
pub const LOC_ALIKE13: locations_refs = 84;
pub const LOC_ALIKE12: locations_refs = 83;
pub const LOC_DEADEND9: locations_refs = 82;
pub const LOC_DEADEND8: locations_refs = 81;
pub const LOC_ALIKE11: locations_refs = 80;
pub const LOC_SEWER: locations_refs = 79;
pub const LOC_BOULDERS1: locations_refs = 78;
pub const LOC_TALL: locations_refs = 77;
pub const LOC_TIGHTPLACE: locations_refs = 76;
pub const LOC_WIDEPLACE: locations_refs = 75;
pub const LOC_SECRET3: locations_refs = 74;
pub const LOC_DEADCRAWL: locations_refs = 73;
pub const LOC_LOWROOM: locations_refs = 72;
pub const LOC_THREEJUNCTION: locations_refs = 71;
pub const LOC_SECRET2: locations_refs = 70;
pub const LOC_SECRET1: locations_refs = 69;
pub const LOC_SLAB: locations_refs = 68;
pub const LOC_EASTEND: locations_refs = 67;
pub const LOC_SWISSCHEESE: locations_refs = 66;
pub const LOC_BEDQUILT: locations_refs = 65;
pub const LOC_COMPLEX: locations_refs = 64;
pub const LOC_DEADEND7: locations_refs = 63;
pub const LOC_CROSSOVER: locations_refs = 62;
pub const LOC_LONGWEST: locations_refs = 61;
pub const LOC_LONGEAST: locations_refs = 60;
pub const LOC_PARALLEL2: locations_refs = 59;
pub const LOC_DEADEND6: locations_refs = 58;
pub const LOC_PITBRINK: locations_refs = 57;
pub const LOC_DEADEND5: locations_refs = 56;
pub const LOC_ALIKE10: locations_refs = 55;
pub const LOC_DEADEND4: locations_refs = 54;
pub const LOC_ALIKE9: locations_refs = 53;
pub const LOC_ALIKE8: locations_refs = 52;
pub const LOC_ALIKE7: locations_refs = 51;
pub const LOC_ALIKE6: locations_refs = 50;
pub const LOC_ALIKE5: locations_refs = 49;
pub const LOC_DEADEND3: locations_refs = 48;
pub const LOC_DEADEND2: locations_refs = 47;
pub const LOC_DEADEND1: locations_refs = 46;
pub const LOC_ALIKE4: locations_refs = 45;
pub const LOC_ALIKE3: locations_refs = 44;
pub const LOC_ALIKE2: locations_refs = 43;
pub const LOC_ALIKE1: locations_refs = 42;
pub const LOC_MISTWEST: locations_refs = 41;
pub const LOC_PARALLEL1: locations_refs = 40;
pub const LOC_DUSTY: locations_refs = 39;
pub const LOC_SMALLPIT: locations_refs = 38;
pub const LOC_SMALLPITBRINK: locations_refs = 37;
pub const LOC_BROKEN: locations_refs = 36;
pub const LOC_WINDOW1: locations_refs = 35;
pub const LOC_JUMBLE: locations_refs = 34;
pub const LOC_Y2: locations_refs = 33;
pub const LOC_SNAKEBLOCK: locations_refs = 32;
pub const LOC_BUILDING1: locations_refs = 31;
pub const LOC_WESTSIDE: locations_refs = 30;
pub const LOC_SOUTHSIDE: locations_refs = 29;
pub const LOC_FLOORHOLE: locations_refs = 28;
pub const LOC_WESTBANK: locations_refs = 27;
pub const LOC_CLIMBSTALK: locations_refs = 26;
pub const LOC_WESTPIT: locations_refs = 25;
pub const LOC_EASTPIT: locations_refs = 24;
pub const LOC_WESTEND: locations_refs = 23;
pub const LOC_DOME: locations_refs = 22;
pub const LOC_NOMAKE: locations_refs = 21;
pub const LOC_NECKBROKE: locations_refs = 20;
pub const LOC_KINGHALL: locations_refs = 19;
pub const LOC_NUGGET: locations_refs = 18;
pub const LOC_EASTBANK: locations_refs = 17;
pub const LOC_CRACK: locations_refs = 16;
pub const LOC_MISTHALL: locations_refs = 15;
pub const LOC_PITTOP: locations_refs = 14;
pub const LOC_BIRD: locations_refs = 13;
pub const LOC_AWKWARD: locations_refs = 12;
pub const LOC_DEBRIS: locations_refs = 11;
pub const LOC_COBBLE: locations_refs = 10;
pub const LOC_BELOWGRATE: locations_refs = 9;
pub const LOC_GRATE: locations_refs = 8;
pub const LOC_SLIT: locations_refs = 7;
pub const LOC_CLIFF: locations_refs = 6;
pub const LOC_ROADEND: locations_refs = 5;
pub const LOC_VALLEY: locations_refs = 4;
pub const LOC_BUILDING: locations_refs = 3;
pub const LOC_HILL: locations_refs = 2;
pub const LOC_START: locations_refs = 1;
pub const LOC_NOWHERE: locations_refs = 0;
pub type object_refs = ::core::ffi::c_uint;
pub const OBJ_69: object_refs = 69;
pub const SAPPH: object_refs = 68;
pub const AMBER: object_refs = 67;
pub const JADE: object_refs = 66;
pub const RUBY: object_refs = 65;
pub const CHAIN: object_refs = 64;
pub const OBJ_63: object_refs = 63;
pub const RUG: object_refs = 62;
pub const PEARL: object_refs = 61;
pub const PYRAMID: object_refs = 60;
pub const EMERALD: object_refs = 59;
pub const VASE: object_refs = 58;
pub const TRIDENT: object_refs = 57;
pub const EGGS: object_refs = 56;
pub const CHEST: object_refs = 55;
pub const COINS: object_refs = 54;
pub const OBJ_53: object_refs = 53;
pub const OBJ_52: object_refs = 52;
pub const OBJ_51: object_refs = 51;
pub const NUGGET: object_refs = 50;
pub const SIGN: object_refs = 49;
pub const OBJ_48: object_refs = 48;
pub const OBJ_47: object_refs = 47;
pub const OBJ_46: object_refs = 46;
pub const RESER: object_refs = 45;
pub const BLOOD: object_refs = 44;
pub const CAVITY: object_refs = 43;
pub const URN: object_refs = 42;
pub const OGRE: object_refs = 41;
pub const OBJ_40: object_refs = 40;
pub const BATTERY: object_refs = 39;
pub const VEND: object_refs = 38;
pub const VOLCANO: object_refs = 37;
pub const MESSAG: object_refs = 36;
pub const BEAR: object_refs = 35;
pub const TROLL2: object_refs = 34;
pub const TROLL: object_refs = 33;
pub const CHASM: object_refs = 32;
pub const DRAGON: object_refs = 31;
pub const OBJ_30: object_refs = 30;
pub const OBJ_29: object_refs = 29;
pub const AXE: object_refs = 28;
pub const OBJ_27: object_refs = 27;
pub const OBJ_26: object_refs = 26;
pub const PLANT2: object_refs = 25;
pub const PLANT: object_refs = 24;
pub const MIRROR: object_refs = 23;
pub const OIL: object_refs = 22;
pub const WATER: object_refs = 21;
pub const BOTTLE: object_refs = 20;
pub const FOOD: object_refs = 19;
pub const KNIFE: object_refs = 18;
pub const DWARF: object_refs = 17;
pub const MAGAZINE: object_refs = 16;
pub const OYSTER: object_refs = 15;
pub const CLAM: object_refs = 14;
pub const OBJ_13: object_refs = 13;
pub const FISSURE: object_refs = 12;
pub const SNAKE: object_refs = 11;
pub const PILLOW: object_refs = 10;
pub const DOOR: object_refs = 9;
pub const BIRD: object_refs = 8;
pub const STEPS: object_refs = 7;
pub const ROD2: object_refs = 6;
pub const ROD: object_refs = 5;
pub const CAGE: object_refs = 4;
pub const GRATE: object_refs = 3;
pub const LAMP: object_refs = 2;
pub const KEYS: object_refs = 1;
pub const NO_OBJECT: object_refs = 0;
pub type motion_refs = ::core::ffi::c_uint;
pub const OFFICE: motion_refs = 75;
pub const RESERVOIR: motion_refs = 74;
pub const SHELLROOM: motion_refs = 73;
pub const CAVERN: motion_refs = 72;
pub const ORIENTAL: motion_refs = 71;
pub const PLOVER: motion_refs = 70;
pub const BEDQUILT: motion_refs = 69;
pub const CROSS: motion_refs = 68;
pub const CAVE: motion_refs = 67;
pub const MOT_66: motion_refs = 66;
pub const PLUGH: motion_refs = 65;
pub const ENTRANCE: motion_refs = 64;
pub const DEPRESSION: motion_refs = 63;
pub const XYZZY: motion_refs = 62;
pub const MOT_61: motion_refs = 61;
pub const MOT_60: motion_refs = 60;
pub const MOT_59: motion_refs = 59;
pub const MOT_58: motion_refs = 58;
pub const LOOK: motion_refs = 57;
pub const MOT_56: motion_refs = 56;
pub const MOT_55: motion_refs = 55;
pub const MOT_54: motion_refs = 54;
pub const MOT_53: motion_refs = 53;
pub const MOT_52: motion_refs = 52;
pub const MOT_51: motion_refs = 51;
pub const NW: motion_refs = 50;
pub const SW: motion_refs = 49;
pub const SE: motion_refs = 48;
pub const NE: motion_refs = 47;
pub const SOUTH: motion_refs = 46;
pub const NORTH: motion_refs = 45;
pub const WEST: motion_refs = 44;
pub const EAST: motion_refs = 43;
pub const MOT_42: motion_refs = 42;
pub const MOT_41: motion_refs = 41;
pub const MOT_40: motion_refs = 40;
pub const MOT_39: motion_refs = 39;
pub const MOT_38: motion_refs = 38;
pub const RIGHT: motion_refs = 37;
pub const LEFT: motion_refs = 36;
pub const MOT_35: motion_refs = 35;
pub const MOT_34: motion_refs = 34;
pub const MOT_33: motion_refs = 33;
pub const MOT_32: motion_refs = 32;
pub const MOT_31: motion_refs = 31;
pub const DOWN: motion_refs = 30;
pub const UP: motion_refs = 29;
pub const MOT_28: motion_refs = 28;
pub const MOT_27: motion_refs = 27;
pub const MOT_26: motion_refs = 26;
pub const MOT_25: motion_refs = 25;
pub const MOT_24: motion_refs = 24;
pub const MOT_23: motion_refs = 23;
pub const MOT_22: motion_refs = 22;
pub const NUL: motion_refs = 21;
pub const MOT_20: motion_refs = 20;
pub const INSIDE: motion_refs = 19;
pub const MOT_18: motion_refs = 18;
pub const CRAWL: motion_refs = 17;
pub const MOT_16: motion_refs = 16;
pub const MOT_15: motion_refs = 15;
pub const STREAM: motion_refs = 14;
pub const MOT_13: motion_refs = 13;
pub const MOT_12: motion_refs = 12;
pub const OUTSIDE: motion_refs = 11;
pub const MOT_10: motion_refs = 10;
pub const MOT_9: motion_refs = 9;
pub const BACK: motion_refs = 8;
pub const FORWARD: motion_refs = 7;
pub const MOT_6: motion_refs = 6;
pub const MOT_5: motion_refs = 5;
pub const MOT_4: motion_refs = 4;
pub const ENTER: motion_refs = 3;
pub const MOT_2: motion_refs = 2;
pub const HERE: motion_refs = 1;
pub const MOT_0: motion_refs = 0;
pub type action_refs = ::core::ffi::c_uint;
pub const ACT_VERSION: action_refs = 57;
pub const NEWS: action_refs = 56;
pub const YES: action_refs = 55;
pub const WIZARD: action_refs = 54;
pub const SWIM: action_refs = 53;
pub const INFO: action_refs = 52;
pub const STOP: action_refs = 51;
pub const FBOMB: action_refs = 50;
pub const MIST: action_refs = 49;
pub const LOST: action_refs = 48;
pub const DIG: action_refs = 47;
pub const TREE: action_refs = 46;
pub const False: action_refs = 45;
pub const HELP: action_refs = 44;
pub const INVALIDMAGIC: action_refs = 43;
pub const THANKYOU: action_refs = 42;
pub const ACT_UNKNOWN: action_refs = 41;
pub const WASTE: action_refs = 40;
pub const SEED: action_refs = 39;
pub const PART: action_refs = 38;
pub const LISTEN: action_refs = 37;
pub const FLY: action_refs = 36;
pub const RESUME: action_refs = 35;
pub const SAVE: action_refs = 34;
pub const WAKE: action_refs = 33;
pub const BREAK: action_refs = 32;
pub const READ: action_refs = 31;
pub const BRIEF: action_refs = 30;
pub const FUM: action_refs = 29;
pub const FOO: action_refs = 28;
pub const FOE: action_refs = 27;
pub const FIE: action_refs = 26;
pub const FEE: action_refs = 25;
pub const SCORE: action_refs = 24;
pub const BLAST: action_refs = 23;
pub const FILL: action_refs = 22;
pub const FEED: action_refs = 21;
pub const INVENTORY: action_refs = 20;
pub const FIND: action_refs = 19;
pub const QUIT: action_refs = 18;
pub const THROW: action_refs = 17;
pub const RUB: action_refs = 16;
pub const DRINK: action_refs = 15;
pub const EAT: action_refs = 14;
pub const POUR: action_refs = 13;
pub const ATTACK: action_refs = 12;
pub const GO: action_refs = 11;
pub const TAME: action_refs = 10;
pub const WAVE: action_refs = 9;
pub const EXTINGUISH: action_refs = 8;
pub const LIGHT: action_refs = 7;
pub const LOCK: action_refs = 6;
pub const NOTHING: action_refs = 5;
pub const UNLOCK: action_refs = 4;
pub const SAY: action_refs = 3;
pub const DROP: action_refs = 2;
pub const CARRY: action_refs = 1;
pub const ACT_NULL: action_refs = 0;
pub type bugtype = ::core::ffi::c_uint;
pub const ACTION_RETURNED_PHASE_CODE_BEYOND_END_OF_SWITCH: bugtype = 8;
pub const SPEECHPART_NOT_TRANSITIVE_OR_INTRANSITIVE_OR_UNKNOWN: bugtype = 7;
pub const HINT_NUMBER_EXCEEDS_GOTO_LIST: bugtype = 6;
pub const LOCATION_HAS_NO_TRAVEL_ENTRIES: bugtype = 5;
pub const CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION: bugtype = 4;
pub const TRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST: bugtype = 3;
pub const INTRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST: bugtype = 2;
pub const VOCABULARY_TYPE_N_OVER_1000_NOT_BETWEEN_0_AND_3: bugtype = 1;
pub const SPECIAL_TRAVEL_500_GT_L_GT_300_EXCEEDS_GOTO_LIST: bugtype = 0;
pub type speaktype = ::core::ffi::c_uint;
pub const change: speaktype = 4;
pub const study: speaktype = 3;
pub const hear: speaktype = 2;
pub const look: speaktype = 1;
pub const touch: speaktype = 0;
pub type termination = ::core::ffi::c_uint;
pub const scoregame: termination = 2;
pub const quitgame: termination = 1;
pub const endgame: termination = 0;
pub type speechpart = ::core::ffi::c_uint;
pub const transitive: speechpart = 2;
pub const intransitive: speechpart = 1;
pub const unknown: speechpart = 0;
pub type word_type_t = ::core::ffi::c_uint;
pub const NUMERIC: word_type_t = 4;
pub const ACTION: word_type_t = 3;
pub const OBJECT: word_type_t = 2;
pub const MOTION: word_type_t = 1;
pub const NO_WORD_TYPE: word_type_t = 0;
pub type scorebonus = ::core::ffi::c_uint;
pub const victory: scorebonus = 3;
pub const defeat: scorebonus = 2;
pub const splatter: scorebonus = 1;
pub const none: scorebonus = 0;
pub type score_t = scorebonus;
pub type phase_codes_t = ::core::ffi::c_uint;
pub const GO_DWARFWAKE: phase_codes_t = 7;
pub const GO_UNKNOWN: phase_codes_t = 6;
pub const GO_WORD2: phase_codes_t = 5;
pub const GO_CHECKHINT: phase_codes_t = 4;
pub const GO_CLEAROBJ: phase_codes_t = 3;
pub const GO_TOP: phase_codes_t = 2;
pub const GO_MOVE: phase_codes_t = 1;
pub const GO_TERMINATE: phase_codes_t = 0;
pub type vocab_t = ::core::ffi::c_int;
pub type verb_t = ::core::ffi::c_int;
pub type obj_t = ::core::ffi::c_int;
pub type loc_t = ::core::ffi::c_int;
pub type turn_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct game_t {
    pub lcg_x: int32_t,
    pub abbnum: ::core::ffi::c_int,
    pub bonus: score_t,
    pub chloc: loc_t,
    pub chloc2: loc_t,
    pub clock1: turn_t,
    pub clock2: turn_t,
    pub clshnt: bool,
    pub closed: bool,
    pub closng: bool,
    pub lmwarn: bool,
    pub novice: bool,
    pub panic: bool,
    pub wzdark: bool,
    pub blooded: bool,
    pub conds: ::core::ffi::c_int,
    pub detail: ::core::ffi::c_int,
    pub dflag: ::core::ffi::c_int,
    pub dkill: ::core::ffi::c_int,
    pub dtotal: ::core::ffi::c_int,
    pub foobar: ::core::ffi::c_int,
    pub holdng: ::core::ffi::c_int,
    pub igo: ::core::ffi::c_int,
    pub iwest: ::core::ffi::c_int,
    pub knfloc: ::core::ffi::c_int,
    pub limit: turn_t,
    pub loc: loc_t,
    pub newloc: loc_t,
    pub numdie: turn_t,
    pub oldloc: loc_t,
    pub oldlc2: loc_t,
    pub oldobj: obj_t,
    pub saved: ::core::ffi::c_int,
    pub tally: ::core::ffi::c_int,
    pub thresh: ::core::ffi::c_int,
    pub trndex: turn_t,
    pub trnluz: turn_t,
    pub turns: turn_t,
    pub zzword: [::core::ffi::c_char; 6],
    pub abbrev: [::core::ffi::c_int; 185],
    pub atloc: [::core::ffi::c_int; 185],
    pub dseen: [::core::ffi::c_int; 7],
    pub dloc: [loc_t; 7],
    pub odloc: [loc_t; 7],
    pub fixed: [loc_t; 70],
    pub link: [obj_t; 139],
    pub place: [loc_t; 70],
    pub hinted: [::core::ffi::c_int; 10],
    pub hintlc: [::core::ffi::c_int; 10],
    pub prop: [::core::ffi::c_int; 70],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct command_word_t {
    pub raw: [::core::ffi::c_char; 1024],
    pub id: vocab_t,
    pub type_0: word_type_t,
}
pub type command_state_t = ::core::ffi::c_uint;
pub const EXECUTED: command_state_t = 6;
pub const PROCESSING: command_state_t = 5;
pub const PREPROCESSED: command_state_t = 4;
pub const GIVEN: command_state_t = 3;
pub const TOKENIZED: command_state_t = 2;
pub const RAW: command_state_t = 1;
pub const EMPTY: command_state_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct command_t {
    pub part: speechpart,
    pub word: [command_word_t; 2],
    pub verb: verb_t,
    pub obj: obj_t,
    pub state: command_state_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline]
unsafe extern "C" fn atol(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_long {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SILENT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const NOBJECTS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const BIRD_ENDSTATE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const LAMP_DARK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LAMP_BRIGHT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GRATE_CLOSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GRATE_OPEN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BIRD_UNCAGED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BIRD_CAGED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BIRD_FOREST_UNCAGED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DOOR_RUSTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DOOR_UNRUSTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SNAKE_CHASED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const UNBRIDGED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BRIDGED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WATER_BOTTLE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EMPTY_BOTTLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const OIL_BOTTLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MIRROR_BROKEN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PLANT_THIRSTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const AXE_HERE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const AXE_LOST: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DRAGON_BARS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DRAGON_DEAD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DRAGON_BLOODLESS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const TROLL_UNPAID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TROLL_PAIDONCE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TROLL_GONE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const UNTAMED_BEAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SITTING_BEAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CONTENTED_BEAR: ::core::ffi::c_int = 2;
pub const BEAR_DEAD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const VEND_BLOCKS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const VEND_UNBLOCKS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FRESH_BATTERIES: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URN_EMPTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URN_DARK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URN_LIT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const CAVITY_FULL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CAVITY_EMPTY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WATERS_UNPARTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const WATERS_PARTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EGGS_HERE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EGGS_VANISHED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EGGS_DONE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const VASE_WHOLE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const VASE_DROPPED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const VASE_BROKEN: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const RUG_FLOOR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const RUG_HOVER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const CHAIN_HEAP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CHAIN_FIXED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const AMBER_IN_ROCK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NDWARVES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PIRATE: ::core::ffi::c_int = NDWARVES;
pub const INVLIMIT: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const INTRANSITIVE: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PANICTIME: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const WORD_NOT_FOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const WORD_EMPTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CARRIED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STATE_NOTFOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STATE_FOUND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STATE_IN_CAVITY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FIXED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_FREE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn attack(mut command: command_t) -> phase_codes_t {
    let mut verb: verb_t = command.verb;
    let mut obj: obj_t = command.obj;
    if obj == INTRANSITIVE {
        let mut changes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if atdwrf(game.loc) > 0 as ::core::ffi::c_int {
            obj = DWARF as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if game.place[SNAKE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[SNAKE as ::core::ffi::c_int as usize] == game.loc
            || game.place[SNAKE as ::core::ffi::c_int as usize] == CARRIED
        {
            obj = SNAKE as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if (game.place[DRAGON as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[DRAGON as ::core::ffi::c_int as usize] == game.loc)
            && game.prop[DRAGON as ::core::ffi::c_int as usize] == DRAGON_BARS
        {
            obj = DRAGON as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if game.place[TROLL as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[TROLL as ::core::ffi::c_int as usize] == game.loc
        {
            obj = TROLL as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if game.place[OGRE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[OGRE as ::core::ffi::c_int as usize] == game.loc
        {
            obj = OGRE as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if (game.place[BEAR as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BEAR as ::core::ffi::c_int as usize] == game.loc
            || game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[BEAR as ::core::ffi::c_int as usize] == UNTAMED_BEAR
        {
            obj = BEAR as ::core::ffi::c_int as obj_t;
            changes += 1;
        }
        if obj == INTRANSITIVE {
            if (game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
                || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED)
                && verb != THROW as ::core::ffi::c_int
            {
                obj = BIRD as ::core::ffi::c_int as obj_t;
                changes += 1;
            }
            if (game.place[VEND as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[VEND as ::core::ffi::c_int as usize] == game.loc
                || game.place[VEND as ::core::ffi::c_int as usize] == CARRIED)
                && verb != THROW as ::core::ffi::c_int
            {
                obj = VEND as ::core::ffi::c_int as obj_t;
                changes += 1;
            }
            if game.place[CLAM as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[CLAM as ::core::ffi::c_int as usize] == game.loc
                || game.place[CLAM as ::core::ffi::c_int as usize] == CARRIED
                || (game.place[OYSTER as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[OYSTER as ::core::ffi::c_int as usize] == game.loc
                    || game.place[OYSTER as ::core::ffi::c_int as usize] == CARRIED)
            {
                obj = CLAM as ::core::ffi::c_int as obj_t;
                changes += 1;
            }
        }
        if changes >= 2 as ::core::ffi::c_int {
            return GO_UNKNOWN;
        }
    }
    if obj == BIRD as ::core::ffi::c_int {
        if game.closed {
            rspeak(UNHAPPY_BIRD as ::core::ffi::c_int as vocab_t);
        } else {
            move_0(
                BIRD as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
            rspeak(BIRD_DEAD as ::core::ffi::c_int as vocab_t);
        }
        return GO_CLEAROBJ;
    }
    if obj == VEND as ::core::ffi::c_int {
        state_change(
            VEND as ::core::ffi::c_int as obj_t,
            if game.prop[VEND as ::core::ffi::c_int as usize] == VEND_BLOCKS {
                VEND_UNBLOCKS
            } else {
                VEND_BLOCKS
            },
        );
        return GO_CLEAROBJ;
    }
    if obj == BEAR as ::core::ffi::c_int {
        match game.prop[BEAR as ::core::ffi::c_int as usize] {
            UNTAMED_BEAR => {
                rspeak(BEAR_HANDS as ::core::ffi::c_int as vocab_t);
            }
            SITTING_BEAR => {
                rspeak(BEAR_CONFUSED as ::core::ffi::c_int as vocab_t);
            }
            CONTENTED_BEAR => {
                rspeak(BEAR_CONFUSED as ::core::ffi::c_int as vocab_t);
            }
            BEAR_DEAD => {
                rspeak(ALREADY_DEAD as ::core::ffi::c_int as vocab_t);
            }
            _ => {}
        }
        return GO_CLEAROBJ;
    }
    if obj == DRAGON as ::core::ffi::c_int
        && game.prop[DRAGON as ::core::ffi::c_int as usize] == DRAGON_BARS
    {
        rspeak(BARE_HANDS_QUERY as ::core::ffi::c_int as vocab_t);
        if !silent_yes() {
            speak(
                *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                    .offset(NASTY_DRAGON as ::core::ffi::c_int as isize),
            );
            return GO_MOVE;
        }
        state_change(DRAGON as ::core::ffi::c_int as obj_t, DRAGON_DEAD);
        game.prop[RUG as ::core::ffi::c_int as usize] = RUG_FLOOR;
        move_0(DRAGON as ::core::ffi::c_int as obj_t + NOBJECTS, IS_FIXED);
        move_0(RUG as ::core::ffi::c_int as obj_t + NOBJECTS, IS_FREE);
        move_0(
            DRAGON as ::core::ffi::c_int as obj_t,
            LOC_SECRET5 as ::core::ffi::c_int as loc_t,
        );
        move_0(
            RUG as ::core::ffi::c_int as obj_t,
            LOC_SECRET5 as ::core::ffi::c_int as loc_t,
        );
        drop_0(
            BLOOD as ::core::ffi::c_int as obj_t,
            LOC_SECRET5 as ::core::ffi::c_int as loc_t,
        );
        let mut i: obj_t = 1 as obj_t;
        while i <= NOBJECTS {
            if game.place[i as usize]
                == (*(&raw const objects as *const object_t)
                    .offset(DRAGON as ::core::ffi::c_int as isize))
                .plac
                || game.place[i as usize]
                    == (*(&raw const objects as *const object_t)
                        .offset(DRAGON as ::core::ffi::c_int as isize))
                    .fixd
            {
                move_0(i, LOC_SECRET5 as ::core::ffi::c_int as loc_t);
            }
            i += 1;
        }
        game.loc = LOC_SECRET5 as ::core::ffi::c_int as loc_t;
        return GO_MOVE;
    }
    if obj == OGRE as ::core::ffi::c_int {
        rspeak(OGRE_DODGE as ::core::ffi::c_int as vocab_t);
        if atdwrf(game.loc) == 0 as ::core::ffi::c_int {
            return GO_CLEAROBJ;
        }
        rspeak(KNIFE_THROWN as ::core::ffi::c_int as vocab_t);
        move_0(
            OGRE as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        let mut dwarves: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut i_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i_0 < PIRATE {
            if game.dloc[i_0 as usize] == game.loc {
                dwarves += 1;
                game.dloc[i_0 as usize] = LOC_LONGWEST as ::core::ffi::c_int as loc_t;
                game.dseen[i_0 as usize] = false_0;
            }
            i_0 += 1;
        }
        rspeak(if dwarves > 1 as ::core::ffi::c_int {
            OGRE_PANIC1 as ::core::ffi::c_int as vocab_t
        } else {
            OGRE_PANIC2 as ::core::ffi::c_int as vocab_t
        });
        return GO_CLEAROBJ;
    }
    match obj {
        INTRANSITIVE => {
            rspeak(NO_TARGET as ::core::ffi::c_int as vocab_t);
        }
        14 | 15 => {
            rspeak(SHELL_IMPERVIOUS as ::core::ffi::c_int as vocab_t);
        }
        11 => {
            rspeak(SNAKE_WARNING as ::core::ffi::c_int as vocab_t);
        }
        17 => {
            if game.closed {
                return GO_DWARFWAKE;
            }
            rspeak(BARE_HANDS_QUERY as ::core::ffi::c_int as vocab_t);
        }
        31 => {
            rspeak(ALREADY_DEAD as ::core::ffi::c_int as vocab_t);
        }
        33 => {
            rspeak(ROCKY_TROLL as ::core::ffi::c_int as vocab_t);
        }
        _ => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        }
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn bigwords(mut id: vocab_t) -> phase_codes_t {
    if game.foobar == WORD_EMPTY && id == FEE as ::core::ffi::c_int
        || game.foobar == FEE as ::core::ffi::c_int && id == FIE as ::core::ffi::c_int
        || game.foobar == FIE as ::core::ffi::c_int && id == FOE as ::core::ffi::c_int
        || game.foobar == FOE as ::core::ffi::c_int && id == FOO as ::core::ffi::c_int
        || game.foobar == FOE as ::core::ffi::c_int && id == FUM as ::core::ffi::c_int
    {
        game.foobar = id as ::core::ffi::c_int;
        if id != FOO as ::core::ffi::c_int && id != FUM as ::core::ffi::c_int {
            rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        game.foobar = WORD_EMPTY;
        if game.place[EGGS as ::core::ffi::c_int as usize]
            == (*(&raw const objects as *const object_t)
                .offset(EGGS as ::core::ffi::c_int as isize))
            .plac
            || game.place[EGGS as ::core::ffi::c_int as usize] == CARRIED
                && game.loc
                    == (*(&raw const objects as *const object_t)
                        .offset(EGGS as ::core::ffi::c_int as isize))
                    .plac
        {
            rspeak(NOTHING_HAPPENS as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        } else {
            if game.place[EGGS as ::core::ffi::c_int as usize] == LOC_NOWHERE as ::core::ffi::c_int
                && game.place[TROLL as ::core::ffi::c_int as usize]
                    == LOC_NOWHERE as ::core::ffi::c_int
                && game.prop[TROLL as ::core::ffi::c_int as usize] == TROLL_UNPAID
            {
                game.prop[TROLL as ::core::ffi::c_int as usize] = TROLL_PAIDONCE;
            }
            if game.place[EGGS as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[EGGS as ::core::ffi::c_int as usize] == game.loc
                || game.place[EGGS as ::core::ffi::c_int as usize] == CARRIED
            {
                pspeak(
                    EGGS as ::core::ffi::c_int as vocab_t,
                    look,
                    true_0 != 0,
                    EGGS_VANISHED,
                );
            } else if game.loc
                == (*(&raw const objects as *const object_t)
                    .offset(EGGS as ::core::ffi::c_int as isize))
                .plac
            {
                pspeak(
                    EGGS as ::core::ffi::c_int as vocab_t,
                    look,
                    true_0 != 0,
                    EGGS_HERE,
                );
            } else {
                pspeak(
                    EGGS as ::core::ffi::c_int as vocab_t,
                    look,
                    true_0 != 0,
                    EGGS_DONE,
                );
            }
            move_0(
                EGGS as ::core::ffi::c_int as obj_t,
                (*(&raw const objects as *const object_t)
                    .offset(EGGS as ::core::ffi::c_int as isize))
                .plac as loc_t,
            );
            return GO_CLEAROBJ;
        }
    } else {
        if game.loc == LOC_GIANTROOM as ::core::ffi::c_int {
            rspeak(START_OVER as ::core::ffi::c_int as vocab_t);
        } else {
            rspeak(WELL_POINTLESS as ::core::ffi::c_int as vocab_t);
        }
        game.foobar = WORD_EMPTY;
        return GO_CLEAROBJ;
    };
}
unsafe extern "C" fn blast() {
    if game.prop[ROD2 as ::core::ffi::c_int as usize] == STATE_NOTFOUND || !game.closed {
        rspeak(REQUIRES_DYNAMITE as ::core::ffi::c_int as vocab_t);
    } else {
        if game.place[ROD2 as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[ROD2 as ::core::ffi::c_int as usize] == game.loc
            || game.place[ROD2 as ::core::ffi::c_int as usize] == CARRIED
        {
            game.bonus = splatter;
            rspeak(SPLATTER_MESSAGE as ::core::ffi::c_int as vocab_t);
        } else if game.loc == LOC_NE as ::core::ffi::c_int {
            game.bonus = defeat;
            rspeak(DEFEAT_MESSAGE as ::core::ffi::c_int as vocab_t);
        } else {
            game.bonus = victory;
            rspeak(VICTORY_MESSAGE as ::core::ffi::c_int as vocab_t);
        }
        terminate(endgame);
    };
}
unsafe extern "C" fn vbreak(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    let mut current_block_8: u64;
    match obj {
        23 => {
            if game.closed {
                state_change(MIRROR as ::core::ffi::c_int as obj_t, MIRROR_BROKEN);
                return GO_DWARFWAKE;
            } else {
                rspeak(TOO_FAR as ::core::ffi::c_int as vocab_t);
            }
            current_block_8 = 11650488183268122163;
        }
        58 => {
            if game.prop[VASE as ::core::ffi::c_int as usize] == VASE_WHOLE {
                if game.place[VASE as ::core::ffi::c_int as usize] == CARRIED {
                    drop_0(VASE as ::core::ffi::c_int as obj_t, game.loc);
                }
                state_change(VASE as ::core::ffi::c_int as obj_t, VASE_BROKEN);
                game.fixed[VASE as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
                current_block_8 = 11650488183268122163;
            } else {
                current_block_8 = 2703866462537666101;
            }
        }
        _ => {
            current_block_8 = 2703866462537666101;
        }
    }
    match current_block_8 {
        2703866462537666101 => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        }
        _ => {}
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn brief() -> phase_codes_t {
    game.abbnum = 10000 as ::core::ffi::c_int;
    game.detail = 3 as ::core::ffi::c_int;
    rspeak(BRIEF_CONFIRM as ::core::ffi::c_int as vocab_t);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn vcarry(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE {
        if game.atloc[game.loc as usize] == NO_OBJECT as ::core::ffi::c_int
            || game.link[game.atloc[game.loc as usize] as usize] != 0 as ::core::ffi::c_int
            || atdwrf(game.loc) > 0 as ::core::ffi::c_int
        {
            return GO_UNKNOWN;
        }
        obj = game.atloc[game.loc as usize] as obj_t;
    }
    if game.place[obj as usize] == CARRIED {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if obj == MESSAG as ::core::ffi::c_int {
        rspeak(REMOVE_MESSAGE as ::core::ffi::c_int as vocab_t);
        move_0(
            MESSAG as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        return GO_CLEAROBJ;
    }
    if game.fixed[obj as usize] != IS_FREE {
        match obj {
            24 => {
                rspeak(
                    if game.prop[PLANT as ::core::ffi::c_int as usize] <= PLANT_THIRSTY {
                        DEEP_ROOTS as ::core::ffi::c_int as vocab_t
                    } else {
                        YOU_JOKING as ::core::ffi::c_int as vocab_t
                    },
                );
            }
            35 => {
                rspeak(
                    if game.prop[BEAR as ::core::ffi::c_int as usize] == SITTING_BEAR {
                        BEAR_CHAINED as ::core::ffi::c_int as vocab_t
                    } else {
                        YOU_JOKING as ::core::ffi::c_int as vocab_t
                    },
                );
            }
            64 => {
                rspeak(
                    if game.prop[BEAR as ::core::ffi::c_int as usize] != UNTAMED_BEAR {
                        STILL_LOCKED as ::core::ffi::c_int as vocab_t
                    } else {
                        YOU_JOKING as ::core::ffi::c_int as vocab_t
                    },
                );
            }
            62 => {
                rspeak(
                    if game.prop[RUG as ::core::ffi::c_int as usize] == RUG_HOVER {
                        RUG_HOVERS as ::core::ffi::c_int as vocab_t
                    } else {
                        YOU_JOKING as ::core::ffi::c_int as vocab_t
                    },
                );
            }
            42 => {
                rspeak(URN_NOBUDGE as ::core::ffi::c_int as vocab_t);
            }
            43 => {
                rspeak(DOUGHNUT_HOLES as ::core::ffi::c_int as vocab_t);
            }
            44 => {
                rspeak(FEW_DROPS as ::core::ffi::c_int as vocab_t);
            }
            49 => {
                rspeak(HAND_PASSTHROUGH as ::core::ffi::c_int as vocab_t);
            }
            _ => {
                rspeak(YOU_JOKING as ::core::ffi::c_int as vocab_t);
            }
        }
        return GO_CLEAROBJ;
    }
    if obj == WATER as ::core::ffi::c_int || obj == OIL as ::core::ffi::c_int {
        if !(game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED)
            || (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
                WATER as ::core::ffi::c_int
            } else {
                (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                    OIL as ::core::ffi::c_int
                } else {
                    NO_OBJECT as ::core::ffi::c_int
                })
            }) != obj
        {
            if !(game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED) {
                rspeak(NO_CONTAINER as ::core::ffi::c_int as vocab_t);
                return GO_CLEAROBJ;
            }
            if game.prop[BOTTLE as ::core::ffi::c_int as usize] == EMPTY_BOTTLE {
                return fill(verb, BOTTLE as ::core::ffi::c_int as obj_t);
            } else {
                rspeak(BOTTLE_FULL as ::core::ffi::c_int as vocab_t);
            }
            return GO_CLEAROBJ;
        }
        obj = BOTTLE as ::core::ffi::c_int as obj_t;
    }
    if game.holdng >= INVLIMIT {
        rspeak(CARRY_LIMIT as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if obj == BIRD as ::core::ffi::c_int
        && game.prop[BIRD as ::core::ffi::c_int as usize] != BIRD_CAGED
        && -(1 as ::core::ffi::c_int) - game.prop[BIRD as ::core::ffi::c_int as usize] != BIRD_CAGED
    {
        if game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_FOREST_UNCAGED {
            move_0(
                BIRD as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
            rspeak(BIRD_CRAP as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        if !(game.place[CAGE as ::core::ffi::c_int as usize] == CARRIED) {
            rspeak(CANNOT_CARRY as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        if game.place[ROD as ::core::ffi::c_int as usize] == CARRIED {
            rspeak(BIRD_EVADES as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        game.prop[BIRD as ::core::ffi::c_int as usize] = BIRD_CAGED;
    }
    if (obj == BIRD as ::core::ffi::c_int || obj == CAGE as ::core::ffi::c_int)
        && (game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_CAGED
            || -(1 as ::core::ffi::c_int) - game.prop[BIRD as ::core::ffi::c_int as usize]
                == BIRD_CAGED)
    {
        carry(
            BIRD as ::core::ffi::c_int as obj_t + CAGE as ::core::ffi::c_int as obj_t - obj,
            game.loc,
        );
    }
    carry(obj, game.loc);
    if obj == BOTTLE as ::core::ffi::c_int
        && (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else {
            (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                OIL as ::core::ffi::c_int
            } else {
                NO_OBJECT as ::core::ffi::c_int
            })
        }) != NO_OBJECT as ::core::ffi::c_int
    {
        game.place[(if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) as usize] = CARRIED as loc_t;
    }
    if (obj == EMERALD as ::core::ffi::c_int
        || obj == RUBY as ::core::ffi::c_int
        || obj == AMBER as ::core::ffi::c_int
        || obj == SAPPH as ::core::ffi::c_int)
        && game.prop[obj as usize] != STATE_FOUND
    {
        game.prop[obj as usize] = STATE_FOUND;
        game.prop[CAVITY as ::core::ffi::c_int as usize] = CAVITY_EMPTY;
    }
    rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn chain(mut verb: verb_t) -> ::core::ffi::c_int {
    if verb != LOCK as ::core::ffi::c_int {
        if game.prop[BEAR as ::core::ffi::c_int as usize] == UNTAMED_BEAR {
            rspeak(BEAR_BLOCKS as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ as ::core::ffi::c_int;
        }
        if game.prop[CHAIN as ::core::ffi::c_int as usize] == CHAIN_HEAP {
            rspeak(ALREADY_UNLOCKED as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ as ::core::ffi::c_int;
        }
        game.prop[CHAIN as ::core::ffi::c_int as usize] = CHAIN_HEAP;
        game.fixed[CHAIN as ::core::ffi::c_int as usize] = IS_FREE as loc_t;
        if game.prop[BEAR as ::core::ffi::c_int as usize] != BEAR_DEAD {
            game.prop[BEAR as ::core::ffi::c_int as usize] = CONTENTED_BEAR;
        }
        match game.prop[BEAR as ::core::ffi::c_int as usize] {
            BEAR_DEAD => {
                game.fixed[BEAR as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
            }
            _ => {
                game.fixed[BEAR as ::core::ffi::c_int as usize] = IS_FREE as loc_t;
            }
        }
        rspeak(CHAIN_UNLOCKED as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ as ::core::ffi::c_int;
    }
    if game.prop[CHAIN as ::core::ffi::c_int as usize] != CHAIN_HEAP {
        rspeak(ALREADY_LOCKED as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ as ::core::ffi::c_int;
    }
    if game.loc
        != (*(&raw const objects as *const object_t).offset(CHAIN as ::core::ffi::c_int as isize))
            .plac
    {
        rspeak(NO_LOCKSITE as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ as ::core::ffi::c_int;
    }
    game.prop[CHAIN as ::core::ffi::c_int as usize] = CHAIN_FIXED;
    if game.place[CHAIN as ::core::ffi::c_int as usize] == CARRIED {
        drop_0(CHAIN as ::core::ffi::c_int as obj_t, game.loc);
    }
    game.fixed[CHAIN as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
    rspeak(CHAIN_LOCKED as ::core::ffi::c_int as vocab_t);
    return GO_CLEAROBJ as ::core::ffi::c_int;
}
unsafe extern "C" fn discard(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == ROD as ::core::ffi::c_int
        && !(game.place[ROD as ::core::ffi::c_int as usize] == CARRIED)
        && game.place[ROD2 as ::core::ffi::c_int as usize] == CARRIED
    {
        obj = ROD2 as ::core::ffi::c_int as obj_t;
    }
    if !(game.place[obj as usize] == CARRIED) {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if (obj == EMERALD as ::core::ffi::c_int
        || obj == RUBY as ::core::ffi::c_int
        || obj == AMBER as ::core::ffi::c_int
        || obj == SAPPH as ::core::ffi::c_int)
        && (game.place[CAVITY as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[CAVITY as ::core::ffi::c_int as usize] == game.loc)
        && game.prop[CAVITY as ::core::ffi::c_int as usize] != CAVITY_FULL
    {
        rspeak(GEM_FITS as ::core::ffi::c_int as vocab_t);
        game.prop[obj as usize] = STATE_IN_CAVITY;
        game.prop[CAVITY as ::core::ffi::c_int as usize] = CAVITY_FULL;
        if (game.place[RUG as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[RUG as ::core::ffi::c_int as usize] == game.loc
            || game.place[RUG as ::core::ffi::c_int as usize] == CARRIED)
            && (obj == EMERALD as ::core::ffi::c_int
                && game.prop[RUG as ::core::ffi::c_int as usize] != RUG_HOVER
                || obj == RUBY as ::core::ffi::c_int
                    && game.prop[RUG as ::core::ffi::c_int as usize] == RUG_HOVER)
        {
            if obj == RUBY as ::core::ffi::c_int {
                rspeak(RUG_SETTLES as ::core::ffi::c_int as vocab_t);
            } else if game.place[RUG as ::core::ffi::c_int as usize] == CARRIED {
                rspeak(RUG_WIGGLES as ::core::ffi::c_int as vocab_t);
            } else {
                rspeak(RUG_RISES as ::core::ffi::c_int as vocab_t);
            }
            if !(game.place[RUG as ::core::ffi::c_int as usize] == CARRIED)
                || obj == RUBY as ::core::ffi::c_int
            {
                let mut k: ::core::ffi::c_int =
                    if game.prop[RUG as ::core::ffi::c_int as usize] == RUG_HOVER {
                        RUG_FLOOR
                    } else {
                        RUG_HOVER
                    };
                game.prop[RUG as ::core::ffi::c_int as usize] = k;
                if k == RUG_HOVER {
                    k = (*(&raw const objects as *const object_t)
                        .offset(SAPPH as ::core::ffi::c_int as isize))
                    .plac;
                }
                move_0(RUG as ::core::ffi::c_int as obj_t + NOBJECTS, k as loc_t);
            }
        }
        drop_0(obj, game.loc);
        return GO_CLEAROBJ;
    }
    if obj == COINS as ::core::ffi::c_int
        && (game.place[VEND as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[VEND as ::core::ffi::c_int as usize] == game.loc
            || game.place[VEND as ::core::ffi::c_int as usize] == CARRIED)
    {
        move_0(
            COINS as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        drop_0(BATTERY as ::core::ffi::c_int as obj_t, game.loc);
        pspeak(
            BATTERY as ::core::ffi::c_int as vocab_t,
            look,
            true_0 != 0,
            FRESH_BATTERIES,
        );
        return GO_CLEAROBJ;
    }
    if (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
        WATER as ::core::ffi::c_int
    } else {
        (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        })
    }) == obj
    {
        obj = BOTTLE as ::core::ffi::c_int as obj_t;
    }
    if obj == BOTTLE as ::core::ffi::c_int
        && (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else {
            (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                OIL as ::core::ffi::c_int
            } else {
                NO_OBJECT as ::core::ffi::c_int
            })
        }) != NO_OBJECT as ::core::ffi::c_int
    {
        game.place[(if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
    }
    if obj == BEAR as ::core::ffi::c_int
        && (game.place[TROLL as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[TROLL as ::core::ffi::c_int as usize] == game.loc)
    {
        state_change(TROLL as ::core::ffi::c_int as obj_t, TROLL_GONE);
        move_0(
            TROLL as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        move_0(TROLL as ::core::ffi::c_int as obj_t + NOBJECTS, IS_FREE);
        move_0(
            TROLL2 as ::core::ffi::c_int as obj_t,
            (*(&raw const objects as *const object_t).offset(TROLL as ::core::ffi::c_int as isize))
                .plac as loc_t,
        );
        move_0(
            TROLL2 as ::core::ffi::c_int as obj_t + NOBJECTS,
            (*(&raw const objects as *const object_t).offset(TROLL as ::core::ffi::c_int as isize))
                .fixd as loc_t,
        );
        juggle(CHASM as ::core::ffi::c_int as obj_t);
        drop_0(obj, game.loc);
        return GO_CLEAROBJ;
    }
    if obj == VASE as ::core::ffi::c_int {
        if game.loc
            != (*(&raw const objects as *const object_t)
                .offset(PILLOW as ::core::ffi::c_int as isize))
            .plac
        {
            state_change(
                VASE as ::core::ffi::c_int as obj_t,
                if game.place[PILLOW as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[PILLOW as ::core::ffi::c_int as usize] == game.loc
                {
                    VASE_WHOLE
                } else {
                    VASE_DROPPED
                },
            );
            if game.prop[VASE as ::core::ffi::c_int as usize] != VASE_WHOLE {
                game.fixed[VASE as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
            }
            drop_0(obj, game.loc);
            return GO_CLEAROBJ;
        }
    }
    if obj == CAGE as ::core::ffi::c_int
        && game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_CAGED
    {
        drop_0(BIRD as ::core::ffi::c_int as obj_t, game.loc);
    }
    if obj == BIRD as ::core::ffi::c_int {
        if (game.place[DRAGON as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[DRAGON as ::core::ffi::c_int as usize] == game.loc)
            && game.prop[DRAGON as ::core::ffi::c_int as usize] == DRAGON_BARS
        {
            rspeak(BIRD_BURNT as ::core::ffi::c_int as vocab_t);
            move_0(
                BIRD as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
            return GO_CLEAROBJ;
        }
        if game.place[SNAKE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[SNAKE as ::core::ffi::c_int as usize] == game.loc
            || game.place[SNAKE as ::core::ffi::c_int as usize] == CARRIED
        {
            rspeak(BIRD_ATTACKS as ::core::ffi::c_int as vocab_t);
            if game.closed {
                return GO_DWARFWAKE;
            }
            move_0(
                SNAKE as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
            game.prop[SNAKE as ::core::ffi::c_int as usize] = SNAKE_CHASED;
        } else {
            rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
        }
        game.prop[BIRD as ::core::ffi::c_int as usize] = if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        {
            BIRD_FOREST_UNCAGED
        } else {
            BIRD_UNCAGED
        };
        drop_0(obj, game.loc);
        return GO_CLEAROBJ;
    }
    rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
    drop_0(obj, game.loc);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn drink(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE
        && (if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        {
            (if tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
            {
                OIL as ::core::ffi::c_int
            } else {
                WATER as ::core::ffi::c_int
            })
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) != WATER as ::core::ffi::c_int
        && ((if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else {
            (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                OIL as ::core::ffi::c_int
            } else {
                NO_OBJECT as ::core::ffi::c_int
            })
        }) != WATER as ::core::ffi::c_int
            || !(game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
                || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED))
    {
        return GO_UNKNOWN;
    }
    if obj == BLOOD as ::core::ffi::c_int {
        move_0(
            BLOOD as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        state_change(DRAGON as ::core::ffi::c_int as obj_t, DRAGON_BLOODLESS);
        game.blooded = true_0 != 0;
        return GO_CLEAROBJ;
    }
    if obj != INTRANSITIVE && obj != WATER as ::core::ffi::c_int {
        rspeak(RIDICULOUS_ATTEMPT as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
        WATER as ::core::ffi::c_int
    } else {
        (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        })
    }) == WATER as ::core::ffi::c_int
        && (game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED)
    {
        game.place[WATER as ::core::ffi::c_int as usize] =
            LOC_NOWHERE as ::core::ffi::c_int as loc_t;
        state_change(BOTTLE as ::core::ffi::c_int as obj_t, EMPTY_BOTTLE);
        return GO_CLEAROBJ;
    }
    speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn eat(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    let mut current_block_5: u64;
    match obj {
        INTRANSITIVE => {
            if !(game.place[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.place[FOOD as ::core::ffi::c_int as usize] == CARRIED)
            {
                return GO_UNKNOWN;
            }
            current_block_5 = 18074684788597781328;
        }
        19 => {
            current_block_5 = 18074684788597781328;
        }
        8 | 11 | 14 | 15 | 17 | 31 | 33 | 35 | 41 => {
            rspeak(LOST_APPETITE as ::core::ffi::c_int as vocab_t);
            current_block_5 = 13109137661213826276;
        }
        _ => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
            current_block_5 = 13109137661213826276;
        }
    }
    match current_block_5 {
        18074684788597781328 => {
            move_0(
                FOOD as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
            rspeak(THANKS_DELICIOUS as ::core::ffi::c_int as vocab_t);
        }
        _ => {}
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn extinguish(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE {
        if (game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_BRIGHT
        {
            obj = LAMP as ::core::ffi::c_int as obj_t;
        }
        if (game.place[URN as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[URN as ::core::ffi::c_int as usize] == game.loc
            || game.place[URN as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[URN as ::core::ffi::c_int as usize] == URN_LIT
        {
            obj = URN as ::core::ffi::c_int as obj_t;
        }
        if obj == INTRANSITIVE {
            return GO_UNKNOWN;
        }
    }
    match obj {
        42 => {
            if game.prop[URN as ::core::ffi::c_int as usize] != URN_EMPTY {
                state_change(URN as ::core::ffi::c_int as obj_t, URN_DARK);
            } else {
                pspeak(
                    URN as ::core::ffi::c_int as vocab_t,
                    change,
                    true_0 != 0,
                    URN_DARK,
                );
            }
        }
        2 => {
            state_change(LAMP as ::core::ffi::c_int as obj_t, LAMP_DARK);
            rspeak(
                if !tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
                    || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
                        || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
                        || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED))
                {
                    PITCH_DARK as ::core::ffi::c_int as vocab_t
                } else {
                    NO_MESSAGE as ::core::ffi::c_int as vocab_t
                },
            );
        }
        31 | 37 => {
            rspeak(BEYOND_POWER as ::core::ffi::c_int as vocab_t);
        }
        _ => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        }
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn feed(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    match obj {
        8 => {
            rspeak(BIRD_PINING as ::core::ffi::c_int as vocab_t);
        }
        31 => {
            if game.prop[DRAGON as ::core::ffi::c_int as usize] != DRAGON_BARS {
                rspeak(RIDICULOUS_ATTEMPT as ::core::ffi::c_int as vocab_t);
            } else {
                rspeak(NOTHING_EDIBLE as ::core::ffi::c_int as vocab_t);
            }
        }
        11 => {
            if !game.closed
                && (game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
                    || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED)
            {
                move_0(
                    BIRD as ::core::ffi::c_int as obj_t,
                    LOC_NOWHERE as ::core::ffi::c_int as loc_t,
                );
                rspeak(BIRD_DEVOURED as ::core::ffi::c_int as vocab_t);
            } else {
                rspeak(NOTHING_EDIBLE as ::core::ffi::c_int as vocab_t);
            }
        }
        33 => {
            rspeak(TROLL_VICES as ::core::ffi::c_int as vocab_t);
        }
        17 => {
            if game.place[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.place[FOOD as ::core::ffi::c_int as usize] == CARRIED
            {
                game.dflag += 2 as ::core::ffi::c_int;
                rspeak(REALLY_MAD as ::core::ffi::c_int as vocab_t);
            } else {
                speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
            }
        }
        35 => {
            if game.prop[BEAR as ::core::ffi::c_int as usize] == BEAR_DEAD {
                rspeak(RIDICULOUS_ATTEMPT as ::core::ffi::c_int as vocab_t);
            } else if game.prop[BEAR as ::core::ffi::c_int as usize] == UNTAMED_BEAR {
                if game.place[FOOD as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[FOOD as ::core::ffi::c_int as usize] == game.loc
                    || game.place[FOOD as ::core::ffi::c_int as usize] == CARRIED
                {
                    move_0(
                        FOOD as ::core::ffi::c_int as obj_t,
                        LOC_NOWHERE as ::core::ffi::c_int as loc_t,
                    );
                    game.fixed[AXE as ::core::ffi::c_int as usize] = IS_FREE as loc_t;
                    game.prop[AXE as ::core::ffi::c_int as usize] = AXE_HERE;
                    state_change(BEAR as ::core::ffi::c_int as obj_t, SITTING_BEAR);
                } else {
                    rspeak(NOTHING_EDIBLE as ::core::ffi::c_int as vocab_t);
                }
            } else {
                speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
            }
        }
        41 => {
            if game.place[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[FOOD as ::core::ffi::c_int as usize] == game.loc
                || game.place[FOOD as ::core::ffi::c_int as usize] == CARRIED
            {
                rspeak(OGRE_FULL as ::core::ffi::c_int as vocab_t);
            } else {
                speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
            }
        }
        _ => {
            rspeak(AM_GAME as ::core::ffi::c_int as vocab_t);
        }
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn fill(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == VASE as ::core::ffi::c_int {
        if (if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        {
            (if tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
            {
                OIL as ::core::ffi::c_int
            } else {
                WATER as ::core::ffi::c_int
            })
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) == NO_OBJECT as ::core::ffi::c_int
        {
            rspeak(FILL_INVALID as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        if !(game.place[VASE as ::core::ffi::c_int as usize] == CARRIED) {
            rspeak(ARENT_CARRYING as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        rspeak(SHATTER_VASE as ::core::ffi::c_int as vocab_t);
        game.prop[VASE as ::core::ffi::c_int as usize] = VASE_BROKEN;
        game.fixed[VASE as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
        drop_0(VASE as ::core::ffi::c_int as obj_t, game.loc);
        return GO_CLEAROBJ;
    }
    if obj == URN as ::core::ffi::c_int {
        if game.prop[URN as ::core::ffi::c_int as usize] != URN_EMPTY {
            rspeak(FULL_URN as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        if !(game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED)
        {
            rspeak(FILL_INVALID as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        let mut k: ::core::ffi::c_int =
            if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
                WATER as ::core::ffi::c_int
            } else if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                OIL as ::core::ffi::c_int
            } else {
                NO_OBJECT as ::core::ffi::c_int
            };
        match k {
            21 => {
                game.prop[BOTTLE as ::core::ffi::c_int as usize] = EMPTY_BOTTLE;
                rspeak(WATER_URN as ::core::ffi::c_int as vocab_t);
            }
            22 => {
                game.prop[URN as ::core::ffi::c_int as usize] = URN_DARK;
                game.prop[BOTTLE as ::core::ffi::c_int as usize] = EMPTY_BOTTLE;
                rspeak(OIL_URN as ::core::ffi::c_int as vocab_t);
            }
            0 | _ => {
                rspeak(FILL_INVALID as ::core::ffi::c_int as vocab_t);
                return GO_CLEAROBJ;
            }
        }
        game.place[k as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
        return GO_CLEAROBJ;
    }
    if obj != INTRANSITIVE && obj != BOTTLE as ::core::ffi::c_int {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if obj == INTRANSITIVE
        && !(game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
            || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED)
    {
        return GO_UNKNOWN;
    }
    if (game.place[URN as ::core::ffi::c_int as usize] == game.loc
        || game.fixed[URN as ::core::ffi::c_int as usize] == game.loc
        || game.place[URN as ::core::ffi::c_int as usize] == CARRIED)
        && game.prop[URN as ::core::ffi::c_int as usize] != URN_EMPTY
    {
        rspeak(URN_NOPOUR as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
        WATER as ::core::ffi::c_int
    } else {
        (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        })
    }) != NO_OBJECT as ::core::ffi::c_int
    {
        rspeak(BOTTLE_FULL as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if (if tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        != 0
    {
        (if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        {
            OIL as ::core::ffi::c_int
        } else {
            WATER as ::core::ffi::c_int
        })
    } else {
        NO_OBJECT as ::core::ffi::c_int
    }) == NO_OBJECT as ::core::ffi::c_int
    {
        rspeak(NO_LIQUID as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    state_change(
        BOTTLE as ::core::ffi::c_int as obj_t,
        if (if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        {
            (if tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
            {
                OIL as ::core::ffi::c_int
            } else {
                WATER as ::core::ffi::c_int
            })
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) == OIL as ::core::ffi::c_int
        {
            OIL_BOTTLE
        } else {
            WATER_BOTTLE
        },
    );
    if game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED {
        game.place[(if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) as usize] = CARRIED as loc_t;
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn find(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if game.place[obj as usize] == CARRIED {
        rspeak(ALREADY_CARRYING as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if game.closed {
        rspeak(NEEDED_NEARBY as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if game.place[obj as usize] == game.loc
        || game.fixed[obj as usize] == game.loc
        || (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else {
            (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                OIL as ::core::ffi::c_int
            } else {
                NO_OBJECT as ::core::ffi::c_int
            })
        }) == obj
            && (game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc)
        || obj
            == (if tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                2 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
            {
                (if tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
                    != 0
                {
                    OIL as ::core::ffi::c_int
                } else {
                    WATER as ::core::ffi::c_int
                })
            } else {
                NO_OBJECT as ::core::ffi::c_int
            })
        || obj == DWARF as ::core::ffi::c_int && atdwrf(game.loc) > 0 as ::core::ffi::c_int
    {
        rspeak(YOU_HAVEIT as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn fly(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE {
        if !(game.place[RUG as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[RUG as ::core::ffi::c_int as usize] == game.loc
            || game.place[RUG as ::core::ffi::c_int as usize] == CARRIED)
        {
            rspeak(FLAP_ARMS as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        if game.prop[RUG as ::core::ffi::c_int as usize] != RUG_HOVER {
            rspeak(RUG_NOTHING2 as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        obj = RUG as ::core::ffi::c_int as obj_t;
    }
    if obj != RUG as ::core::ffi::c_int {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if game.prop[RUG as ::core::ffi::c_int as usize] != RUG_HOVER {
        rspeak(RUG_NOTHING1 as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    game.oldlc2 = game.oldloc;
    game.oldloc = game.loc;
    if game.prop[SAPPH as ::core::ffi::c_int as usize] == STATE_NOTFOUND {
        game.newloc = game.place[SAPPH as ::core::ffi::c_int as usize];
        rspeak(RUG_GOES as ::core::ffi::c_int as vocab_t);
    } else {
        game.newloc = LOC_CLIFF as ::core::ffi::c_int as loc_t;
        rspeak(RUG_RETURNS as ::core::ffi::c_int as vocab_t);
    }
    return GO_TERMINATE;
}
unsafe extern "C" fn inven() -> phase_codes_t {
    let mut empty: bool = true_0 != 0;
    let mut i: obj_t = 1 as obj_t;
    while i <= NOBJECTS {
        if !(i == BEAR as ::core::ffi::c_int || !(game.place[i as usize] == CARRIED)) {
            if empty {
                rspeak(NOW_HOLDING as ::core::ffi::c_int as vocab_t);
                empty = false_0 != 0;
            }
            pspeak(
                i as vocab_t,
                touch,
                false_0 != 0,
                -(1 as ::core::ffi::c_int),
            );
        }
        i += 1;
    }
    if game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED {
        rspeak(TAME_BEAR as ::core::ffi::c_int as vocab_t);
    }
    if empty {
        rspeak(NO_CARRY as ::core::ffi::c_int as vocab_t);
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn light(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE {
        let mut selects: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if (game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
            && game.limit >= 0 as ::core::ffi::c_int
        {
            obj = LAMP as ::core::ffi::c_int as obj_t;
            selects += 1;
        }
        if (game.place[URN as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[URN as ::core::ffi::c_int as usize] == game.loc
            || game.place[URN as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[URN as ::core::ffi::c_int as usize] == URN_DARK
        {
            obj = URN as ::core::ffi::c_int as obj_t;
            selects += 1;
        }
        if selects != 1 as ::core::ffi::c_int {
            return GO_UNKNOWN;
        }
    }
    match obj {
        42 => {
            state_change(
                URN as ::core::ffi::c_int as obj_t,
                if game.prop[URN as ::core::ffi::c_int as usize] == URN_EMPTY {
                    URN_EMPTY
                } else {
                    URN_LIT
                },
            );
        }
        2 => {
            if game.limit < 0 as ::core::ffi::c_int {
                rspeak(LAMP_OUT as ::core::ffi::c_int as vocab_t);
            } else {
                state_change(LAMP as ::core::ffi::c_int as obj_t, LAMP_BRIGHT);
                if game.wzdark {
                    return GO_TOP;
                }
            }
        }
        _ => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        }
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn listen() -> phase_codes_t {
    let mut sound: vocab_t =
        (*(&raw const locations as *const location_t).offset(game.loc as isize)).sound as vocab_t;
    if sound != SILENT {
        rspeak(sound);
        if !(*(&raw const locations as *const location_t).offset(game.loc as isize)).loud {
            rspeak(NO_MESSAGE as ::core::ffi::c_int as vocab_t);
        }
        return GO_CLEAROBJ;
    }
    let mut i: obj_t = 1 as obj_t;
    while i <= NOBJECTS {
        if !(game.place[i as usize] == game.loc
            || game.fixed[i as usize] == game.loc
            || game.place[i as usize] == CARRIED)
            || (*(*(&raw const objects as *const object_t).offset(i as isize))
                .sounds
                .offset(0 as ::core::ffi::c_int as isize))
            .is_null()
            || game.prop[i as usize] < 0 as ::core::ffi::c_int
        {
            i += 1;
        } else {
            let mut mi: ::core::ffi::c_int = game.prop[i as usize];
            if i == BIRD as ::core::ffi::c_int {
                mi += 3 as ::core::ffi::c_int * game.blooded as ::core::ffi::c_int;
            }
            pspeak(
                i as vocab_t,
                hear,
                true_0 != 0,
                mi,
                &raw mut game.zzword as *mut ::core::ffi::c_char,
            );
            rspeak(NO_MESSAGE as ::core::ffi::c_int as vocab_t);
            if i == BIRD as ::core::ffi::c_int && mi == BIRD_ENDSTATE {
                move_0(
                    BIRD as ::core::ffi::c_int as obj_t,
                    LOC_NOWHERE as ::core::ffi::c_int as loc_t,
                );
            }
            return GO_CLEAROBJ;
        }
    }
    rspeak(ALL_SILENT as ::core::ffi::c_int as vocab_t);
    return GO_CLEAROBJ;
}
unsafe extern "C" fn lock(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == INTRANSITIVE {
        if game.place[CLAM as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[CLAM as ::core::ffi::c_int as usize] == game.loc
            || game.place[CLAM as ::core::ffi::c_int as usize] == CARRIED
        {
            obj = CLAM as ::core::ffi::c_int as obj_t;
        }
        if game.place[OYSTER as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[OYSTER as ::core::ffi::c_int as usize] == game.loc
            || game.place[OYSTER as ::core::ffi::c_int as usize] == CARRIED
        {
            obj = OYSTER as ::core::ffi::c_int as obj_t;
        }
        if game.place[DOOR as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[DOOR as ::core::ffi::c_int as usize] == game.loc
        {
            obj = DOOR as ::core::ffi::c_int as obj_t;
        }
        if game.place[GRATE as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[GRATE as ::core::ffi::c_int as usize] == game.loc
        {
            obj = GRATE as ::core::ffi::c_int as obj_t;
        }
        if game.place[CHAIN as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[CHAIN as ::core::ffi::c_int as usize] == game.loc
            || game.place[CHAIN as ::core::ffi::c_int as usize] == CARRIED
        {
            obj = CHAIN as ::core::ffi::c_int as obj_t;
        }
        if obj == INTRANSITIVE {
            rspeak(NOTHING_LOCKED as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
    }
    match obj {
        64 => {
            if game.place[KEYS as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[KEYS as ::core::ffi::c_int as usize] == game.loc
                || game.place[KEYS as ::core::ffi::c_int as usize] == CARRIED
            {
                return chain(verb) as phase_codes_t;
            } else {
                rspeak(NO_KEYS as ::core::ffi::c_int as vocab_t);
            }
        }
        3 => {
            if game.place[KEYS as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[KEYS as ::core::ffi::c_int as usize] == game.loc
                || game.place[KEYS as ::core::ffi::c_int as usize] == CARRIED
            {
                if game.closng {
                    rspeak(EXIT_CLOSED as ::core::ffi::c_int as vocab_t);
                    if !game.panic {
                        game.clock2 = PANICTIME as turn_t;
                    }
                    game.panic = true_0 != 0;
                } else {
                    state_change(
                        GRATE as ::core::ffi::c_int as obj_t,
                        if verb == LOCK as ::core::ffi::c_int {
                            GRATE_CLOSED
                        } else {
                            GRATE_OPEN
                        },
                    );
                }
            } else {
                rspeak(NO_KEYS as ::core::ffi::c_int as vocab_t);
            }
        }
        14 => {
            if verb == LOCK as ::core::ffi::c_int {
                rspeak(HUH_MAN as ::core::ffi::c_int as vocab_t);
            } else if !(game.place[TRIDENT as ::core::ffi::c_int as usize] == CARRIED) {
                rspeak(CLAM_OPENER as ::core::ffi::c_int as vocab_t);
            } else {
                move_0(
                    CLAM as ::core::ffi::c_int as obj_t,
                    LOC_NOWHERE as ::core::ffi::c_int as loc_t,
                );
                drop_0(OYSTER as ::core::ffi::c_int as obj_t, game.loc);
                drop_0(
                    PEARL as ::core::ffi::c_int as obj_t,
                    LOC_CULDESAC as ::core::ffi::c_int as loc_t,
                );
                rspeak(PEARL_FALLS as ::core::ffi::c_int as vocab_t);
            }
        }
        15 => {
            if verb == LOCK as ::core::ffi::c_int {
                rspeak(HUH_MAN as ::core::ffi::c_int as vocab_t);
            } else if game.place[OYSTER as ::core::ffi::c_int as usize] == CARRIED {
                rspeak(DROP_OYSTER as ::core::ffi::c_int as vocab_t);
            } else if !(game.place[TRIDENT as ::core::ffi::c_int as usize] == CARRIED) {
                rspeak(OYSTER_OPENER as ::core::ffi::c_int as vocab_t);
            } else {
                rspeak(OYSTER_OPENS as ::core::ffi::c_int as vocab_t);
            }
        }
        9 => {
            rspeak(
                if game.prop[DOOR as ::core::ffi::c_int as usize] == DOOR_UNRUSTED {
                    OK_MAN as ::core::ffi::c_int as vocab_t
                } else {
                    RUSTY_DOOR as ::core::ffi::c_int as vocab_t
                },
            );
        }
        4 => {
            rspeak(NO_LOCK as ::core::ffi::c_int as vocab_t);
        }
        1 => {
            rspeak(CANNOT_UNLOCK as ::core::ffi::c_int as vocab_t);
        }
        _ => {
            speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        }
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn pour(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == BOTTLE as ::core::ffi::c_int || obj == INTRANSITIVE {
        obj = (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
            WATER as ::core::ffi::c_int
        } else if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
            OIL as ::core::ffi::c_int
        } else {
            NO_OBJECT as ::core::ffi::c_int
        }) as obj_t;
    }
    if obj == NO_OBJECT as ::core::ffi::c_int {
        return GO_UNKNOWN;
    }
    if !(game.place[obj as usize] == CARRIED) {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if obj != OIL as ::core::ffi::c_int && obj != WATER as ::core::ffi::c_int {
        rspeak(CANT_POUR as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if (game.place[URN as ::core::ffi::c_int as usize] == game.loc
        || game.fixed[URN as ::core::ffi::c_int as usize] == game.loc
        || game.place[URN as ::core::ffi::c_int as usize] == CARRIED)
        && game.prop[URN as ::core::ffi::c_int as usize] == URN_EMPTY
    {
        return fill(verb, URN as ::core::ffi::c_int as obj_t);
    }
    game.prop[BOTTLE as ::core::ffi::c_int as usize] = EMPTY_BOTTLE;
    game.place[obj as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
    if !(game.place[PLANT as ::core::ffi::c_int as usize] == game.loc
        || game.fixed[PLANT as ::core::ffi::c_int as usize] == game.loc
        || (game.place[DOOR as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[DOOR as ::core::ffi::c_int as usize] == game.loc))
    {
        rspeak(GROUND_WET as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if !(game.place[DOOR as ::core::ffi::c_int as usize] == game.loc
        || game.fixed[DOOR as ::core::ffi::c_int as usize] == game.loc)
    {
        if obj == WATER as ::core::ffi::c_int {
            state_change(
                PLANT as ::core::ffi::c_int as obj_t,
                (game.prop[PLANT as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    % 3 as ::core::ffi::c_int,
            );
            game.prop[PLANT2 as ::core::ffi::c_int as usize] =
                game.prop[PLANT as ::core::ffi::c_int as usize];
            return GO_MOVE;
        } else {
            rspeak(SHAKING_LEAVES as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
    } else {
        state_change(
            DOOR as ::core::ffi::c_int as obj_t,
            if obj == OIL as ::core::ffi::c_int {
                DOOR_UNRUSTED
            } else {
                DOOR_RUSTED
            },
        );
        return GO_CLEAROBJ;
    };
}
unsafe extern "C" fn quit() -> phase_codes_t {
    if yes(
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(REALLY_QUIT as ::core::ffi::c_int as isize),
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(OK_MAN as ::core::ffi::c_int as isize),
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(OK_MAN as ::core::ffi::c_int as isize),
    ) {
        terminate(quitgame);
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn read(mut command: command_t) -> phase_codes_t {
    if command.obj == INTRANSITIVE {
        command.obj = NO_OBJECT as ::core::ffi::c_int as obj_t;
        let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i <= NOBJECTS {
            if (game.place[i as usize] == game.loc
                || game.fixed[i as usize] == game.loc
                || game.place[i as usize] == CARRIED)
                && !(*(*(&raw const objects as *const object_t).offset(i as isize))
                    .texts
                    .offset(0 as ::core::ffi::c_int as isize))
                .is_null()
                && game.prop[i as usize] >= 0 as ::core::ffi::c_int
            {
                command.obj = (command.obj as ::core::ffi::c_int * NOBJECTS + i) as obj_t;
            }
            i += 1;
        }
        if command.obj > NOBJECTS
            || command.obj == NO_OBJECT as ::core::ffi::c_int
            || !tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
                || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
                    || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED))
        {
            return GO_UNKNOWN;
        }
    }
    if !tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
        || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED))
    {
        sspeak(
            NO_SEE as ::core::ffi::c_int,
            &raw mut (*(&raw mut command.word as *mut command_word_t)
                .offset(0 as ::core::ffi::c_int as isize))
            .raw as *mut ::core::ffi::c_char,
        );
    } else if command.obj == OYSTER as ::core::ffi::c_int
        && !game.clshnt
        && game.closed as ::core::ffi::c_int != 0
    {
        game.clshnt = yes(
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(CLUE_QUERY as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(WAYOUT_CLUE as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(OK_MAN as ::core::ffi::c_int as isize),
        );
    } else if (*(*(&raw const objects as *const object_t).offset(command.obj as isize))
        .texts
        .offset(0 as ::core::ffi::c_int as isize))
    .is_null()
        || game.prop[command.obj as usize] == STATE_NOTFOUND
    {
        speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
    } else {
        pspeak(
            command.obj as vocab_t,
            study,
            true_0 != 0,
            game.prop[command.obj as usize],
        );
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn reservoir() -> phase_codes_t {
    if !(game.place[RESER as ::core::ffi::c_int as usize] == game.loc
        || game.fixed[RESER as ::core::ffi::c_int as usize] == game.loc)
        && game.loc != LOC_RESBOTTOM as ::core::ffi::c_int
    {
        rspeak(NOTHING_HAPPENS as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    } else {
        state_change(
            RESER as ::core::ffi::c_int as obj_t,
            if game.prop[RESER as ::core::ffi::c_int as usize] == WATERS_PARTED {
                WATERS_UNPARTED
            } else {
                WATERS_PARTED
            },
        );
        if game.place[RESER as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[RESER as ::core::ffi::c_int as usize] == game.loc
        {
            return GO_CLEAROBJ;
        } else {
            game.oldlc2 = game.loc;
            game.newloc = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
            rspeak(NOT_BRIGHT as ::core::ffi::c_int as vocab_t);
            return GO_TERMINATE;
        }
    };
}
unsafe extern "C" fn rub(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj == URN as ::core::ffi::c_int && game.prop[URN as ::core::ffi::c_int as usize] == URN_LIT
    {
        move_0(
            URN as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        drop_0(AMBER as ::core::ffi::c_int as obj_t, game.loc);
        game.prop[AMBER as ::core::ffi::c_int as usize] = AMBER_IN_ROCK;
        game.tally -= 1;
        drop_0(CAVITY as ::core::ffi::c_int as obj_t, game.loc);
        rspeak(URN_GENIES as ::core::ffi::c_int as vocab_t);
    } else if obj != LAMP as ::core::ffi::c_int {
        rspeak(PECULIAR_NOTHING as ::core::ffi::c_int as vocab_t);
    } else {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
    }
    return GO_CLEAROBJ;
}
unsafe extern "C" fn say(mut command: command_t) -> phase_codes_t {
    if command.word[1 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
        == MOTION as ::core::ffi::c_int as ::core::ffi::c_uint
        && (command.word[1 as ::core::ffi::c_int as usize].id == XYZZY as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == PLUGH as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == PLOVER as ::core::ffi::c_int)
    {
        return GO_WORD2;
    }
    if command.word[1 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
        == ACTION as ::core::ffi::c_int as ::core::ffi::c_uint
        && command.word[1 as ::core::ffi::c_int as usize].id == PART as ::core::ffi::c_int
    {
        return reservoir();
    }
    if command.word[1 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
        == ACTION as ::core::ffi::c_int as ::core::ffi::c_uint
        && (command.word[1 as ::core::ffi::c_int as usize].id == FEE as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == FIE as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == FOE as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == FOO as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == FUM as ::core::ffi::c_int
            || command.word[1 as ::core::ffi::c_int as usize].id == PART as ::core::ffi::c_int)
    {
        return bigwords(command.word[1 as ::core::ffi::c_int as usize].id);
    }
    sspeak(
        OKEY_DOKEY as ::core::ffi::c_int,
        &raw mut (*(&raw mut command.word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_char,
    );
    return GO_CLEAROBJ;
}
unsafe extern "C" fn throw_support(mut spk: vocab_t) -> phase_codes_t {
    rspeak(spk);
    drop_0(AXE as ::core::ffi::c_int as obj_t, game.loc);
    return GO_MOVE;
}
unsafe extern "C" fn throw(mut command: command_t) -> phase_codes_t {
    if !(game.place[command.obj as usize] == CARRIED) {
        speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if (*(&raw const objects as *const object_t).offset(command.obj as isize)).is_treasure
        as ::core::ffi::c_int
        != 0
        && (game.place[TROLL as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[TROLL as ::core::ffi::c_int as usize] == game.loc)
    {
        drop_0(command.obj, LOC_NOWHERE as ::core::ffi::c_int as loc_t);
        move_0(
            TROLL as ::core::ffi::c_int as obj_t,
            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
        );
        move_0(TROLL as ::core::ffi::c_int as obj_t + NOBJECTS, IS_FREE);
        drop_0(
            TROLL2 as ::core::ffi::c_int as obj_t,
            (*(&raw const objects as *const object_t).offset(TROLL as ::core::ffi::c_int as isize))
                .plac as loc_t,
        );
        drop_0(
            TROLL2 as ::core::ffi::c_int as obj_t + NOBJECTS,
            (*(&raw const objects as *const object_t).offset(TROLL as ::core::ffi::c_int as isize))
                .fixd as loc_t,
        );
        juggle(CHASM as ::core::ffi::c_int as obj_t);
        rspeak(TROLL_SATISFIED as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    }
    if command.obj == FOOD as ::core::ffi::c_int
        && (game.place[BEAR as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BEAR as ::core::ffi::c_int as usize] == game.loc
            || game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED)
    {
        command.obj = BEAR as ::core::ffi::c_int as obj_t;
        return feed(command.verb, command.obj);
    }
    if command.obj != AXE as ::core::ffi::c_int {
        return discard(command.verb, command.obj);
    } else {
        if atdwrf(game.loc) <= 0 as ::core::ffi::c_int {
            if (game.place[DRAGON as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[DRAGON as ::core::ffi::c_int as usize] == game.loc)
                && game.prop[DRAGON as ::core::ffi::c_int as usize] == DRAGON_BARS
            {
                return throw_support(DRAGON_SCALES as ::core::ffi::c_int as vocab_t);
            }
            if game.place[TROLL as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[TROLL as ::core::ffi::c_int as usize] == game.loc
            {
                return throw_support(TROLL_RETURNS as ::core::ffi::c_int as vocab_t);
            }
            if game.place[OGRE as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[OGRE as ::core::ffi::c_int as usize] == game.loc
            {
                return throw_support(OGRE_DODGE as ::core::ffi::c_int as vocab_t);
            }
            if (game.place[BEAR as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[BEAR as ::core::ffi::c_int as usize] == game.loc
                || game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED)
                && game.prop[BEAR as ::core::ffi::c_int as usize] == UNTAMED_BEAR
            {
                drop_0(AXE as ::core::ffi::c_int as obj_t, game.loc);
                game.fixed[AXE as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
                juggle(BEAR as ::core::ffi::c_int as obj_t);
                state_change(AXE as ::core::ffi::c_int as obj_t, AXE_LOST);
                return GO_CLEAROBJ;
            }
            command.obj = INTRANSITIVE as obj_t;
            return attack(command);
        }
        if randrange(NDWARVES as int32_t + 1 as int32_t) < game.dflag as int32_t {
            return throw_support(DWARF_DODGES as ::core::ffi::c_int as vocab_t);
        } else {
            let mut i: ::core::ffi::c_int = atdwrf(game.loc);
            game.dseen[i as usize] = false_0;
            game.dloc[i as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
            game.dkill += 1;
            return throw_support(if game.dkill == 1 as ::core::ffi::c_int {
                DWARF_SMOKE as ::core::ffi::c_int as vocab_t
            } else {
                KILLED_DWARF as ::core::ffi::c_int as vocab_t
            });
        }
    };
}
unsafe extern "C" fn wake(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj != DWARF as ::core::ffi::c_int || !game.closed {
        speak((*(&raw const actions as *const action_t).offset(verb as isize)).message);
        return GO_CLEAROBJ;
    } else {
        rspeak(PROD_DWARF as ::core::ffi::c_int as vocab_t);
        return GO_DWARFWAKE;
    };
}
unsafe extern "C" fn seed(mut verb: verb_t, mut arg: *const ::core::ffi::c_char) -> phase_codes_t {
    let mut seed_0: int32_t = strtol(
        arg,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as int32_t;
    speak(
        (*(&raw const actions as *const action_t).offset(verb as isize)).message,
        seed_0,
    );
    set_seed(seed_0);
    game.turns -= 1;
    return GO_TOP;
}
unsafe extern "C" fn waste(mut verb: verb_t, mut turns: turn_t) -> phase_codes_t {
    game.limit -= turns;
    speak(
        (*(&raw const actions as *const action_t).offset(verb as isize)).message,
        game.limit,
    );
    return GO_TOP;
}
unsafe extern "C" fn wave(mut verb: verb_t, mut obj: obj_t) -> phase_codes_t {
    if obj != ROD as ::core::ffi::c_int
        || !(game.place[obj as usize] == CARRIED)
        || !(game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
            || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED)
            && (game.closng as ::core::ffi::c_int != 0
                || !(game.place[FISSURE as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[FISSURE as ::core::ffi::c_int as usize] == game.loc))
    {
        speak(
            if !(game.place[obj as usize] == CARRIED)
                && (obj != ROD as ::core::ffi::c_int
                    || !(game.place[ROD2 as ::core::ffi::c_int as usize] == CARRIED))
            {
                *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                    .offset(ARENT_CARRYING as ::core::ffi::c_int as isize)
            } else {
                (*(&raw const actions as *const action_t).offset(verb as isize)).message
            },
        );
        return GO_CLEAROBJ;
    }
    if game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_UNCAGED
        && game.loc == game.place[STEPS as ::core::ffi::c_int as usize]
        && game.prop[JADE as ::core::ffi::c_int as usize] == STATE_NOTFOUND
    {
        drop_0(JADE as ::core::ffi::c_int as obj_t, game.loc);
        game.prop[JADE as ::core::ffi::c_int as usize] = STATE_FOUND;
        game.tally -= 1;
        rspeak(NECKLACE_FLY as ::core::ffi::c_int as vocab_t);
        return GO_CLEAROBJ;
    } else {
        if game.closed {
            rspeak(
                if game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_CAGED {
                    CAGE_FLY as ::core::ffi::c_int as vocab_t
                } else {
                    FREE_FLY as ::core::ffi::c_int as vocab_t
                },
            );
            return GO_DWARFWAKE;
        }
        if game.closng as ::core::ffi::c_int != 0
            || !(game.place[FISSURE as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[FISSURE as ::core::ffi::c_int as usize] == game.loc)
        {
            rspeak(
                if game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_CAGED {
                    CAGE_FLY as ::core::ffi::c_int as vocab_t
                } else {
                    FREE_FLY as ::core::ffi::c_int as vocab_t
                },
            );
            return GO_CLEAROBJ;
        }
        if game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
            || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED
        {
            rspeak(
                if game.prop[BIRD as ::core::ffi::c_int as usize] == BIRD_CAGED {
                    CAGE_FLY as ::core::ffi::c_int as vocab_t
                } else {
                    FREE_FLY as ::core::ffi::c_int as vocab_t
                },
            );
        }
        state_change(
            FISSURE as ::core::ffi::c_int as obj_t,
            if game.prop[FISSURE as ::core::ffi::c_int as usize] == BRIDGED {
                UNBRIDGED
            } else {
                BRIDGED
            },
        );
        return GO_CLEAROBJ;
    };
}
#[no_mangle]
pub unsafe extern "C" fn action(mut command: command_t) -> phase_codes_t {
    if (*(&raw const actions as *const action_t).offset(command.verb as isize)).noaction {
        speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
        return GO_CLEAROBJ;
    }
    if command.part as ::core::ffi::c_uint == unknown as ::core::ffi::c_int as ::core::ffi::c_uint {
        if !(game.place[command.obj as usize] == game.loc
            || game.fixed[command.obj as usize] == game.loc
            || game.place[command.obj as usize] == CARRIED)
        {
            if !(command.obj == DWARF as ::core::ffi::c_int
                && atdwrf(game.loc) > 0 as ::core::ffi::c_int)
            {
                if !((if game.prop[BOTTLE as ::core::ffi::c_int as usize] == WATER_BOTTLE {
                    WATER as ::core::ffi::c_int
                } else {
                    (if game.prop[BOTTLE as ::core::ffi::c_int as usize] == OIL_BOTTLE {
                        OIL as ::core::ffi::c_int
                    } else {
                        NO_OBJECT as ::core::ffi::c_int
                    })
                }) == command.obj
                    && (game.place[BOTTLE as ::core::ffi::c_int as usize] == game.loc
                        || game.fixed[BOTTLE as ::core::ffi::c_int as usize] == game.loc
                        || game.place[BOTTLE as ::core::ffi::c_int as usize] == CARRIED)
                    || command.obj
                        == (if tstbit(
                            *(&raw mut conditions as *mut ::core::ffi::c_long)
                                .offset(game.loc as isize)
                                as ::core::ffi::c_int,
                            2 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_int
                            != 0
                        {
                            (if tstbit(
                                *(&raw mut conditions as *mut ::core::ffi::c_long)
                                    .offset(game.loc as isize)
                                    as ::core::ffi::c_int,
                                1 as ::core::ffi::c_int,
                            ) as ::core::ffi::c_int
                                != 0
                            {
                                OIL as ::core::ffi::c_int
                            } else {
                                WATER as ::core::ffi::c_int
                            })
                        } else {
                            NO_OBJECT as ::core::ffi::c_int
                        }))
                {
                    if command.obj == OIL as ::core::ffi::c_int
                        && (game.place[URN as ::core::ffi::c_int as usize] == game.loc
                            || game.fixed[URN as ::core::ffi::c_int as usize] == game.loc
                            || game.place[URN as ::core::ffi::c_int as usize] == CARRIED)
                        && game.prop[URN as ::core::ffi::c_int as usize] != URN_EMPTY
                    {
                        command.obj = URN as ::core::ffi::c_int as obj_t;
                    } else if command.obj == PLANT as ::core::ffi::c_int
                        && (game.place[PLANT2 as ::core::ffi::c_int as usize] == game.loc
                            || game.fixed[PLANT2 as ::core::ffi::c_int as usize] == game.loc)
                        && game.prop[PLANT2 as ::core::ffi::c_int as usize] != PLANT_THIRSTY
                    {
                        command.obj = PLANT2 as ::core::ffi::c_int as obj_t;
                    } else if command.obj == KNIFE as ::core::ffi::c_int && game.knfloc == game.loc
                    {
                        game.knfloc = -(1 as ::core::ffi::c_int);
                        rspeak(KNIVES_VANISH as ::core::ffi::c_int as vocab_t);
                        return GO_CLEAROBJ;
                    } else if command.obj == ROD as ::core::ffi::c_int
                        && (game.place[ROD2 as ::core::ffi::c_int as usize] == game.loc
                            || game.fixed[ROD2 as ::core::ffi::c_int as usize] == game.loc
                            || game.place[ROD2 as ::core::ffi::c_int as usize] == CARRIED)
                    {
                        command.obj = ROD2 as ::core::ffi::c_int as obj_t;
                    } else if (command.verb == FIND as ::core::ffi::c_int
                        || command.verb == INVENTORY as ::core::ffi::c_int)
                        && (command.word[1 as ::core::ffi::c_int as usize].id == WORD_EMPTY
                            || command.word[1 as ::core::ffi::c_int as usize].id == WORD_NOT_FOUND)
                    {
                    } else {
                        sspeak(
                            NO_SEE as ::core::ffi::c_int,
                            &raw mut (*(&raw mut command.word as *mut command_word_t)
                                .offset(0 as ::core::ffi::c_int as isize))
                            .raw as *mut ::core::ffi::c_char,
                        );
                        return GO_CLEAROBJ;
                    }
                }
            }
        }
        if command.verb != 0 as ::core::ffi::c_int {
            command.part = transitive;
        }
    }
    match command.part as ::core::ffi::c_uint {
        1 => {
            if command.word[1 as ::core::ffi::c_int as usize].raw[0 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int
                != '\0' as i32
                && command.verb != SAY as ::core::ffi::c_int
            {
                return GO_WORD2;
            }
            if command.verb == SAY as ::core::ffi::c_int {
                command.obj = (if command.word[1 as ::core::ffi::c_int as usize].raw
                    [0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int
                    != '\0' as i32
                {
                    KEYS as ::core::ffi::c_int
                } else {
                    NO_OBJECT as ::core::ffi::c_int
                }) as obj_t;
            }
            if command.obj == NO_OBJECT as ::core::ffi::c_int || command.obj == INTRANSITIVE {
                match command.verb {
                    1 => return vcarry(command.verb, INTRANSITIVE),
                    2 => return GO_UNKNOWN,
                    3 => return GO_UNKNOWN,
                    4 => return lock(command.verb, INTRANSITIVE),
                    5 => {
                        rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
                        return GO_CLEAROBJ;
                    }
                    6 => return lock(command.verb, INTRANSITIVE),
                    7 => return light(command.verb, INTRANSITIVE),
                    8 => return extinguish(command.verb, INTRANSITIVE),
                    9 => return GO_UNKNOWN,
                    10 => return GO_UNKNOWN,
                    11 => {
                        speak(
                            (*(&raw const actions as *const action_t)
                                .offset(command.verb as isize))
                            .message,
                        );
                        return GO_CLEAROBJ;
                    }
                    12 => {
                        command.obj = INTRANSITIVE as obj_t;
                        return attack(command);
                    }
                    13 => return pour(command.verb, INTRANSITIVE),
                    14 => return eat(command.verb, INTRANSITIVE),
                    15 => return drink(command.verb, INTRANSITIVE),
                    16 => return GO_UNKNOWN,
                    17 => return GO_UNKNOWN,
                    18 => return quit(),
                    19 => return GO_UNKNOWN,
                    20 => return inven(),
                    21 => return GO_UNKNOWN,
                    22 => return fill(command.verb, INTRANSITIVE),
                    23 => {
                        blast();
                        return GO_CLEAROBJ;
                    }
                    24 => {
                        score(scoregame);
                        return GO_CLEAROBJ;
                    }
                    25 | 26 | 27 | 28 | 29 => {
                        return bigwords(command.word[0 as ::core::ffi::c_int as usize].id);
                    }
                    30 => return brief(),
                    31 => {
                        command.obj = INTRANSITIVE as obj_t;
                        return read(command);
                    }
                    32 => return GO_UNKNOWN,
                    33 => return GO_UNKNOWN,
                    34 => return suspend() as phase_codes_t,
                    35 => return resume() as phase_codes_t,
                    36 => return fly(command.verb, INTRANSITIVE),
                    37 => return listen(),
                    38 => return reservoir(),
                    39 | 40 => {
                        rspeak(NUMERIC_REQUIRED as ::core::ffi::c_int as vocab_t);
                        return GO_TOP;
                    }
                    _ => {
                        bug(
                            INTRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST,
                            b"INTRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
            }
        }
        2 => {}
        0 => {
            sspeak(
                WHAT_DO as ::core::ffi::c_int,
                &raw mut (*(&raw mut command.word as *mut command_word_t)
                    .offset(0 as ::core::ffi::c_int as isize))
                .raw as *mut ::core::ffi::c_char,
            );
            return GO_CHECKHINT;
        }
        _ => {
            bug(
                SPEECHPART_NOT_TRANSITIVE_OR_INTRANSITIVE_OR_UNKNOWN,
                b"SPEECHPART_NOT_TRANSITIVE_OR_INTRANSITIVE_OR_UNKNOWN\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    match command.verb {
        1 => return vcarry(command.verb, command.obj),
        2 => return discard(command.verb, command.obj),
        3 => return say(command),
        4 => return lock(command.verb, command.obj),
        5 => {
            rspeak(OK_MAN as ::core::ffi::c_int as vocab_t);
            return GO_CLEAROBJ;
        }
        6 => return lock(command.verb, command.obj),
        7 => return light(command.verb, command.obj),
        8 => return extinguish(command.verb, command.obj),
        9 => return wave(command.verb, command.obj),
        10 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        11 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        12 => return attack(command),
        13 => return pour(command.verb, command.obj),
        14 => return eat(command.verb, command.obj),
        15 => return drink(command.verb, command.obj),
        16 => return rub(command.verb, command.obj),
        17 => return throw(command),
        18 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        19 => return find(command.verb, command.obj),
        20 => return find(command.verb, command.obj),
        21 => return feed(command.verb, command.obj),
        22 => return fill(command.verb, command.obj),
        23 => {
            blast();
            return GO_CLEAROBJ;
        }
        24 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        25 | 26 | 27 | 28 | 29 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        30 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        31 => return read(command),
        32 => return vbreak(command.verb, command.obj),
        33 => return wake(command.verb, command.obj),
        34 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        35 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        36 => return fly(command.verb, command.obj),
        37 => {
            speak((*(&raw const actions as *const action_t).offset(command.verb as isize)).message);
            return GO_CLEAROBJ;
        }
        38 => return reservoir(),
        39 => {
            return seed(
                command.verb,
                &raw mut (*(&raw mut command.word as *mut command_word_t)
                    .offset(1 as ::core::ffi::c_int as isize))
                .raw as *mut ::core::ffi::c_char,
            );
        }
        40 => {
            return waste(
                command.verb,
                atol(
                    &raw mut (*(&raw mut command.word as *mut command_word_t)
                        .offset(1 as ::core::ffi::c_int as isize))
                    .raw as *mut ::core::ffi::c_char,
                ) as turn_t,
            );
        }
        _ => {
            bug(
                TRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST,
                b"TRANSITIVE_ACTION_VERB_EXCEEDS_GOTO_LIST\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
