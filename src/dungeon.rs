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
pub struct obituary_t {
    pub query: *const ::core::ffi::c_char,
    pub yes_response: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct turn_threshold_t {
    pub threshold: ::core::ffi::c_int,
    pub point_loss: ::core::ffi::c_int,
    pub message: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct class_t {
    pub threshold: ::core::ffi::c_int,
    pub message: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hint_t {
    pub number: ::core::ffi::c_int,
    pub turns: ::core::ffi::c_int,
    pub penalty: ::core::ffi::c_int,
    pub question: *const ::core::ffi::c_char,
    pub hint: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct motion_t {
    pub words: string_group_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct action_t {
    pub words: string_group_t,
    pub message: *const ::core::ffi::c_char,
    pub noaction: bool,
}
pub type condtype_t = ::core::ffi::c_uint;
pub const cond_not: condtype_t = 4;
pub const cond_with: condtype_t = 3;
pub const cond_carry: condtype_t = 2;
pub const cond_pct: condtype_t = 1;
pub const cond_goto: condtype_t = 0;
pub type desttype_t = ::core::ffi::c_uint;
pub const dest_speak: desttype_t = 2;
pub const dest_special: desttype_t = 1;
pub const dest_goto: desttype_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct travelop_t {
    pub motion: ::core::ffi::c_long,
    pub condtype: ::core::ffi::c_long,
    pub condarg1: ::core::ffi::c_long,
    pub condarg2: ::core::ffi::c_long,
    pub desttype: desttype_t,
    pub destval: ::core::ffi::c_long,
    pub nodwarves: bool,
    pub stop: bool,
}
pub const WATERS_CRASHING: arbitrary_messages_refs = 186;
pub const TOTAL_ROAR: arbitrary_messages_refs = 179;
pub const DULL_RUMBLING: arbitrary_messages_refs = 177;
pub const LOUD_ROAR: arbitrary_messages_refs = 178;
pub const SNAKES_HISSING: arbitrary_messages_refs = 176;
pub const MURMURING_SNORING: arbitrary_messages_refs = 175;
pub const STREAM_SPLASHES: arbitrary_messages_refs = 173;
pub const WIND_WHISTLES: arbitrary_messages_refs = 172;
pub const NO_MEANING: arbitrary_messages_refs = 174;
pub const STREAM_GURGLES: arbitrary_messages_refs = 171;
pub const LOC_REACHDEAD: locations_refs = 177;
pub const LOC_LEDGE: locations_refs = 167;
pub const LOC_NOWHERE: locations_refs = 0;
pub const LOC_STOREROOM: locations_refs = 144;
pub const LOC_BARRENROOM: locations_refs = 130;
pub const LOC_BOULDERS2: locations_refs = 127;
pub const LOC_SECRET6: locations_refs = 121;
pub const LOC_SECRET4: locations_refs = 119;
pub const LOC_DARKROOM: locations_refs = 101;
pub const LOC_PLOVER: locations_refs = 100;
pub const LOC_ORIENTAL: locations_refs = 97;
pub const LOC_WATERFALL: locations_refs = 95;
pub const LOC_GIANTROOM: locations_refs = 92;
pub const LOC_WESTSIDE: locations_refs = 30;
pub const LOC_SOUTHSIDE: locations_refs = 29;
pub const LOC_FLOORHOLE: locations_refs = 28;
pub const LOC_WESTBANK: locations_refs = 27;
pub const LOC_NUGGET: locations_refs = 18;
pub const LOC_ANTEROOM: locations_refs = 106;
pub const LOC_DEBRIS: locations_refs = 11;
pub const LOC_FOREST22: locations_refs = 166;
pub const LOC_RESNORTH: locations_refs = 169;
pub const LOC_RESERVOIR: locations_refs = 113;
pub const LOC_CLIFF: locations_refs = 6;
pub const LOC_LARGE: locations_refs = 143;
pub const LOC_SOFTROOM: locations_refs = 96;
pub const LOC_DEADEND13: locations_refs = 140;
pub const LOC_BREATHTAKING: locations_refs = 126;
pub const LOC_NECHASM: locations_refs = 122;
pub const LOC_SWCHASM: locations_refs = 117;
pub const LOC_WINDOW2: locations_refs = 110;
pub const LOC_WINDOW1: locations_refs = 35;
pub const LOC_TOPSTALACTITE: locations_refs = 111;
pub const LOC_EASTEND: locations_refs = 67;
pub const LOC_WESTEND: locations_refs = 23;
pub const LOC_WESTPIT: locations_refs = 25;
pub const LOC_MIRRORCANYON: locations_refs = 109;
pub const LOC_BUILDING: locations_refs = 3;
pub const LOC_SHELLROOM: locations_refs = 103;
pub const LOC_EASTBANK: locations_refs = 17;
pub const LOC_KINGHALL: locations_refs = 19;
pub const LOC_IMMENSE: locations_refs = 94;
pub const LOC_BIRD: locations_refs = 13;
pub const LOC_MISTHALL: locations_refs = 15;
pub const LOC_PITTOP: locations_refs = 14;
pub const LOC_COBBLE: locations_refs = 10;
pub const LOC_BELOWGRATE: locations_refs = 9;
pub const LOC_GRATE: locations_refs = 8;
pub const LOC_Y2: locations_refs = 33;
pub const LOC_CLIFFLEDGE: locations_refs = 176;
pub const CRAWL: motion_refs = 17;
pub const OUTSIDE: motion_refs = 11;
pub const SW: motion_refs = 49;
pub const NE: motion_refs = 47;
pub const LOC_CLIFFACE: locations_refs = 173;
pub const DOWN: motion_refs = 30;
pub const MOT_56: motion_refs = 56;
pub const LOC_FOOTSLIP: locations_refs = 174;
pub const UP: motion_refs = 29;
pub const LOC_CLIFFTOP: locations_refs = 175;
pub const OBJ_46: object_refs = 46;
pub const LOC_CLIFFBASE: locations_refs = 172;
pub const LOC_STEEP: locations_refs = 171;
pub const SE: motion_refs = 48;
pub const NW: motion_refs = 50;
pub const LOC_TREACHEROUS: locations_refs = 170;
pub const LOC_RESBOTTOM: locations_refs = 168;
pub const SOUTH: motion_refs = 46;
pub const BAD_DIRECTION: arbitrary_messages_refs = 40;
pub const CROSS: motion_refs = 68;
pub const MOT_42: motion_refs = 42;
pub const NORTH: motion_refs = 45;
pub const LOC_NOMAKE: locations_refs = 21;
pub const MOT_39: motion_refs = 39;
pub const LOC_FOREST12: locations_refs = 156;
pub const LOC_FOREST15: locations_refs = 159;
pub const LOC_FOREST11: locations_refs = 155;
pub const WEST: motion_refs = 44;
pub const LOC_FOREST8: locations_refs = 152;
pub const EAST: motion_refs = 43;
pub const LOC_FOREST21: locations_refs = 165;
pub const LOC_FOREST18: locations_refs = 162;
pub const LOC_ROADEND: locations_refs = 5;
pub const LOC_FOREST20: locations_refs = 164;
pub const LOC_FOREST13: locations_refs = 157;
pub const LOC_FOREST19: locations_refs = 163;
pub const LOC_HILL: locations_refs = 2;
pub const LOC_FOREST2: locations_refs = 146;
pub const LOC_FOREST17: locations_refs = 161;
pub const LOC_FOREST16: locations_refs = 160;
pub const LOC_FOREST14: locations_refs = 158;
pub const LOC_FOREST1: locations_refs = 145;
pub const LOC_VALLEY: locations_refs = 4;
pub const LOC_FOREST9: locations_refs = 153;
pub const LOC_FOREST10: locations_refs = 154;
pub const LOC_SLIT: locations_refs = 7;
pub const LOC_FOREST7: locations_refs = 151;
pub const LOC_FOREST6: locations_refs = 150;
pub const LOC_FOREST5: locations_refs = 149;
pub const LOC_FOREST4: locations_refs = 148;
pub const LOC_FOREST3: locations_refs = 147;
pub const LOC_START: locations_refs = 1;
pub const OGRE_SNARL: arbitrary_messages_refs = 48;
pub const OGRE: object_refs = 41;
pub const LOC_ROUGHHEWN: locations_refs = 141;
pub const LOC_BADDIRECTION: locations_refs = 142;
pub const LOC_DIFFERENT2: locations_refs = 112;
pub const LOC_DIFFERENT10: locations_refs = 138;
pub const LOC_DIFFERENT9: locations_refs = 137;
pub const LOC_DIFFERENT8: locations_refs = 136;
pub const LOC_DIFFERENT7: locations_refs = 135;
pub const LOC_DIFFERENT6: locations_refs = 134;
pub const LOC_DIFFERENT5: locations_refs = 133;
pub const LOC_DIFFERENT4: locations_refs = 132;
pub const LOC_DIFFERENT3: locations_refs = 131;
pub const LOC_DIFFERENT1: locations_refs = 107;
pub const LOC_DIFFERENT11: locations_refs = 139;
pub const MOT_28: motion_refs = 28;
pub const LOC_FORK: locations_refs = 124;
pub const MOT_15: motion_refs = 15;
pub const LOC_BARRENFRONT: locations_refs = 129;
pub const ENTER: motion_refs = 3;
pub const MOT_40: motion_refs = 40;
pub const INSIDE: motion_refs = 19;
pub const LOC_LIMESTONE: locations_refs = 128;
pub const LOC_WARMWALLS: locations_refs = 125;
pub const LOC_GRUESOME: locations_refs = 178;
pub const RIDICULOUS_ATTEMPT: arbitrary_messages_refs = 75;
pub const MOT_23: motion_refs = 23;
pub const RIGHT: motion_refs = 37;
pub const LEFT: motion_refs = 36;
pub const LOC_CORRIDOR: locations_refs = 123;
pub const CROSS_BRIDGE: arbitrary_messages_refs = 64;
pub const MOT_41: motion_refs = 41;
pub const TROLL_BLOCKS: arbitrary_messages_refs = 120;
pub const TROLL: object_refs = 33;
pub const NASTY_DRAGON: arbitrary_messages_refs = 114;
pub const FORWARD: motion_refs = 7;
pub const LOC_SECRET3: locations_refs = 74;
pub const LOC_SECRET1: locations_refs = 69;
pub const LOC_LOWROOM: locations_refs = 72;
pub const BRIDGE_GONE: arbitrary_messages_refs = 121;
pub const LOC_WINDING: locations_refs = 118;
pub const GRATE_NOWAY: arbitrary_messages_refs = 61;
pub const LOC_NE: locations_refs = 115;
pub const LOC_SW: locations_refs = 116;
pub const LOC_ALIKE13: locations_refs = 84;
pub const LOC_ALIKE4: locations_refs = 45;
pub const LOC_ALIKE9: locations_refs = 53;
pub const LOC_ALIKE6: locations_refs = 50;
pub const LOC_SECRET2: locations_refs = 70;
pub const LOC_NECKBROKE: locations_refs = 20;
pub const LOC_THREEJUNCTION: locations_refs = 71;
pub const RESERVOIR: motion_refs = 74;
pub const WAY_BLOCKED: arbitrary_messages_refs = 88;
pub const FUTILE_CRAWL: arbitrary_messages_refs = 44;
pub const LOC_LONGWEST: locations_refs = 61;
pub const LOC_WITTSEND: locations_refs = 108;
pub const LOC_BEDQUILT: locations_refs = 65;
pub const LOC_COMPLEX: locations_refs = 64;
pub const SHELLROOM: motion_refs = 73;
pub const LOC_SLOPING1: locations_refs = 104;
pub const LOC_CULDESAC: locations_refs = 105;
pub const OYSTER_BLOCKER: arbitrary_messages_refs = 82;
pub const OYSTER: object_refs = 15;
pub const CLAM_BLOCKER: arbitrary_messages_refs = 81;
pub const CLAM: object_refs = 14;
pub const LOC_ARCHED: locations_refs = 102;
pub const MOT_38: motion_refs = 38;
pub const PLOVER: motion_refs = 70;
pub const MOT_22: motion_refs = 22;
pub const LOC_FOOF6: locations_refs = 184;
pub const EMERALD: object_refs = 59;
pub const LOC_ALCOVE: locations_refs = 99;
pub const LOC_MISTY: locations_refs = 98;
pub const CAVERN: motion_refs = 72;
pub const ORIENTAL: motion_refs = 71;
pub const LOC_SWISSCHEESE: locations_refs = 66;
pub const LOC_INCLINE: locations_refs = 91;
pub const MOT_27: motion_refs = 27;
pub const RUSTY_DOOR: arbitrary_messages_refs = 76;
pub const LOC_CAVEIN: locations_refs = 93;
pub const LOC_NARROW: locations_refs = 88;
pub const LOC_ALIKE8: locations_refs = 52;
pub const LOC_ALIKE12: locations_refs = 83;
pub const LOC_DEADEND12: locations_refs = 114;
pub const LOC_PITBRINK: locations_refs = 57;
pub const LOC_DEADEND10: locations_refs = 85;
pub const LOC_ALIKE3: locations_refs = 44;
pub const LOC_ALIKE11: locations_refs = 80;
pub const LOC_DEADEND8: locations_refs = 81;
pub const LOC_ALIKE1: locations_refs = 42;
pub const LOC_TALL: locations_refs = 77;
pub const LOC_BOULDERS1: locations_refs = 78;
pub const LOC_WIDEPLACE: locations_refs = 75;
pub const LOC_TIGHTPLACE: locations_refs = 76;
pub const LOC_SECRET5: locations_refs = 120;
pub const LOC_DEADCRAWL: locations_refs = 73;
pub const BEDQUILT: motion_refs = 69;
pub const LOC_SLAB: locations_refs = 68;
pub const MOT_61: motion_refs = 61;
pub const LOC_EASTPIT: locations_refs = 24;
pub const MOT_31: motion_refs = 31;
pub const MOT_25: motion_refs = 25;
pub const LOC_DUSTY: locations_refs = 39;
pub const MOT_59: motion_refs = 59;
pub const LOC_CROSSOVER: locations_refs = 62;
pub const LOC_DEADEND7: locations_refs = 63;
pub const LOC_LONGEAST: locations_refs = 60;
pub const MOT_52: motion_refs = 52;
pub const LOC_MISTWEST: locations_refs = 41;
pub const LOC_DEADEND6: locations_refs = 58;
pub const LOC_ALIKE10: locations_refs = 55;
pub const LOC_DEADEND5: locations_refs = 56;
pub const LOC_DEADEND4: locations_refs = 54;
pub const LOC_ALIKE7: locations_refs = 51;
pub const LOC_DEADEND11: locations_refs = 86;
pub const LOC_ALIKE5: locations_refs = 49;
pub const LOC_ALIKE14: locations_refs = 87;
pub const LOC_DEADEND2: locations_refs = 47;
pub const LOC_DEADEND1: locations_refs = 46;
pub const LOC_ALIKE2: locations_refs = 43;
pub const LOC_DEADEND9: locations_refs = 82;
pub const LOC_DEADEND3: locations_refs = 48;
pub const LOC_PARALLEL2: locations_refs = 59;
pub const MOT_58: motion_refs = 58;
pub const LOC_BROKEN: locations_refs = 36;
pub const DONT_FIT: arbitrary_messages_refs = 63;
pub const MOT_5: motion_refs = 5;
pub const MOT_4: motion_refs = 4;
pub const STREAM: motion_refs = 14;
pub const MOT_60: motion_refs = 60;
pub const LOC_SMALLPITBRINK: locations_refs = 37;
pub const LOC_SMALLPIT: locations_refs = 38;
pub const MOT_55: motion_refs = 55;
pub const LOC_FOOF5: locations_refs = 183;
pub const LOC_JUMBLE: locations_refs = 34;
pub const MOT_54: motion_refs = 54;
pub const MOT_53: motion_refs = 53;
pub const LOC_FOOF4: locations_refs = 182;
pub const PLUGH: motion_refs = 65;
pub const LOC_PLANTTOP: locations_refs = 90;
pub const LOC_NOCLIMB: locations_refs = 89;
pub const LOC_PARALLEL1: locations_refs = 40;
pub const NO_CROSS: arbitrary_messages_refs = 65;
pub const LOC_CLIMBSTALK: locations_refs = 26;
pub const LOC_BUILDING1: locations_refs = 31;
pub const TOO_FAR: arbitrary_messages_refs = 108;
pub const MOT_66: motion_refs = 66;
pub const LOC_SNAKEBLOCK: locations_refs = 32;
pub const SNAKE: object_refs = 11;
pub const MOT_10: motion_refs = 10;
pub const LOC_DOME: locations_refs = 22;
pub const NUGGET: object_refs = 50;
pub const MOT_35: motion_refs = 35;
pub const MOT_34: motion_refs = 34;
pub const LOC_CRACK: locations_refs = 16;
pub const MOT_33: motion_refs = 33;
pub const MOT_51: motion_refs = 51;
pub const ENTRANCE: motion_refs = 64;
pub const DEPRESSION: motion_refs = 63;
pub const LOC_AWKWARD: locations_refs = 12;
pub const LOC_FOOF2: locations_refs = 180;
pub const XYZZY: motion_refs = 62;
pub const MOT_24: motion_refs = 24;
pub const MOT_18: motion_refs = 18;
pub const MOT_20: motion_refs = 20;
pub const MOT_13: motion_refs = 13;
pub const MOT_12: motion_refs = 12;
pub const MOT_6: motion_refs = 6;
pub const MOT_16: motion_refs = 16;
pub const MOT_2: motion_refs = 2;
pub const UPSTREAM_DOWNSTREAM: arbitrary_messages_refs = 184;
pub const LOC_SEWER: locations_refs = 79;
pub const LOC_FOOF3: locations_refs = 181;
pub const LOC_FOOF1: locations_refs = 179;
pub const MOT_32: motion_refs = 32;
pub const WHICH_WAY: arbitrary_messages_refs = 58;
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
pub const FOREST_QUERY: arbitrary_messages_refs = 185;
pub const TOOK_LONG: arbitrary_messages_refs = 183;
pub const NOT_BRIGHT: arbitrary_messages_refs = 182;
pub const FEW_DROPS: arbitrary_messages_refs = 181;
pub const BIRD_CRAP: arbitrary_messages_refs = 180;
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
pub const TROLL_SATISFIED: arbitrary_messages_refs = 119;
pub const TROLL_RETURNS: arbitrary_messages_refs = 118;
pub const ROCKY_TROLL: arbitrary_messages_refs = 117;
pub const BRIEF_CONFIRM: arbitrary_messages_refs = 116;
pub const BIRD_BURNT: arbitrary_messages_refs = 115;
pub const DRAGON_SCALES: arbitrary_messages_refs = 113;
pub const WELL_POINTLESS: arbitrary_messages_refs = 112;
pub const START_OVER: arbitrary_messages_refs = 111;
pub const SHELL_IMPERVIOUS: arbitrary_messages_refs = 110;
pub const DWARF_SMOKE: arbitrary_messages_refs = 109;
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
pub const OYSTER_OPENS: arbitrary_messages_refs = 87;
pub const PEARL_FALLS: arbitrary_messages_refs = 86;
pub const OYSTER_OPENER: arbitrary_messages_refs = 85;
pub const CLAM_OPENER: arbitrary_messages_refs = 84;
pub const DROP_OYSTER: arbitrary_messages_refs = 83;
pub const MUST_DROP: arbitrary_messages_refs = 80;
pub const KNIVES_VANISH: arbitrary_messages_refs = 79;
pub const DEEP_ROOTS: arbitrary_messages_refs = 78;
pub const SHAKING_LEAVES: arbitrary_messages_refs = 77;
pub const NO_LIQUID: arbitrary_messages_refs = 74;
pub const BOTTLE_FULL: arbitrary_messages_refs = 73;
pub const NO_CONTAINER: arbitrary_messages_refs = 72;
pub const REALLY_MAD: arbitrary_messages_refs = 71;
pub const NOTHING_EDIBLE: arbitrary_messages_refs = 70;
pub const BIRD_DEVOURED: arbitrary_messages_refs = 69;
pub const BIRD_PINING: arbitrary_messages_refs = 68;
pub const NOW_HOLDING: arbitrary_messages_refs = 67;
pub const NO_CARRY: arbitrary_messages_refs = 66;
pub const YOU_HAVEIT: arbitrary_messages_refs = 62;
pub const CARRY_LIMIT: arbitrary_messages_refs = 60;
pub const FORGOT_PATH: arbitrary_messages_refs = 59;
pub const CANT_POUR: arbitrary_messages_refs = 57;
pub const GROUND_WET: arbitrary_messages_refs = 56;
pub const PECULIAR_NOTHING: arbitrary_messages_refs = 55;
pub const THANKS_DELICIOUS: arbitrary_messages_refs = 54;
pub const LOST_APPETITE: arbitrary_messages_refs = 53;
pub const FEET_WET: arbitrary_messages_refs = 52;
pub const REQUIRES_DYNAMITE: arbitrary_messages_refs = 51;
pub const WELCOME_YOU: arbitrary_messages_refs = 50;
pub const HUH_MAN: arbitrary_messages_refs = 49;
pub const NEARBY: arbitrary_messages_refs = 47;
pub const NEED_DETAIL: arbitrary_messages_refs = 46;
pub const FOLLOW_STREAM: arbitrary_messages_refs = 45;
pub const CANNOT_UNLOCK: arbitrary_messages_refs = 43;
pub const OK_MAN: arbitrary_messages_refs = 42;
pub const TWO_WORDS: arbitrary_messages_refs = 41;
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
pub const VASE: object_refs = 58;
pub const TRIDENT: object_refs = 57;
pub const EGGS: object_refs = 56;
pub const CHEST: object_refs = 55;
pub const COINS: object_refs = 54;
pub const OBJ_53: object_refs = 53;
pub const OBJ_52: object_refs = 52;
pub const OBJ_51: object_refs = 51;
pub const SIGN: object_refs = 49;
pub const OBJ_48: object_refs = 48;
pub const OBJ_47: object_refs = 47;
pub const RESER: object_refs = 45;
pub const BLOOD: object_refs = 44;
pub const CAVITY: object_refs = 43;
pub const URN: object_refs = 42;
pub const OBJ_40: object_refs = 40;
pub const BATTERY: object_refs = 39;
pub const VEND: object_refs = 38;
pub const VOLCANO: object_refs = 37;
pub const MESSAG: object_refs = 36;
pub const BEAR: object_refs = 35;
pub const TROLL2: object_refs = 34;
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
pub const OBJ_13: object_refs = 13;
pub const FISSURE: object_refs = 12;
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
pub const CAVE: motion_refs = 67;
pub const LOOK: motion_refs = 57;
pub const MOT_26: motion_refs = 26;
pub const NUL: motion_refs = 21;
pub const MOT_9: motion_refs = 9;
pub const BACK: motion_refs = 8;
pub const HERE: motion_refs = 1;
pub const MOT_0: motion_refs = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SILENT: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const COND_LIT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const COND_OILY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const COND_FLUID: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const COND_NOARRR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const COND_NOBACK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const COND_ABOVE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const COND_DEEP: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const COND_FOREST: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const COND_HCAVE: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const COND_HBIRD: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const COND_HSNAKE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const COND_HMAZE: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const COND_HDARK: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const COND_HWITT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const COND_HCLIFF: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const COND_HWOODS: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const COND_HOGRE: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const COND_HJADE: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
#[no_mangle]
pub static mut arbitrary_messages: [*const ::core::ffi::c_char; 209] = [
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"Somewhere nearby is Colossal Cave, where others have found fortunes in\ntreasure and gold, though it is rumored that some who enter are never\nseen again.  Magic is said to work in the cave.  I will be your eyes\nand hands.  Direct me with commands of 1 or 2 words.  I should warn\nyou that I look at only the first five letters of each word, so you'll\nhave to enter \"northeast\" as \"ne\" to distinguish it from \"north\".\nYou can type \"help\" for some general hints.  For information on how\nto end your adventure, scoring, etc., type \"info\".\n\t\t\t      - - -\nThis program was originally developed by Willie Crowther.  Most of the\nfeatures of the current program were added by Don Woods.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"A little dwarf with a big knife blocks your way.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"A little dwarf just walked around a corner, saw you, threw a little\naxe at you which missed, cursed, and ran away.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There are %d threatening little dwarves in the room with you.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"There is a threatening little dwarf in the room with you!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"One sharp nasty knife is thrown at you!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"A hollow voice says \"PLUGH\".\0" as *const u8 as *const ::core::ffi::c_char,
    b"It gets you!\0" as *const u8 as *const ::core::ffi::c_char,
    b"It misses!\0" as *const u8 as *const ::core::ffi::c_char,
    b"I am unsure how you are facing.  Use compass points or nearby objects.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I don't know in from out here.  Use compass points or name something\nin the general direction you want to go.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I don't know how to apply that word here.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I'm game.  Would you care to explain how?\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Sorry, but I am not allowed to give more detail.  I will repeat the\nlong description of your location.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"It is now pitch dark.  If you proceed you will likely fall into a pit.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"If you prefer, simply type w rather than west.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Do you really want to quit now?\0" as *const u8 as *const ::core::ffi::c_char,
    b"You fell into a pit and broke every bone in your body!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You are already carrying it!\0" as *const u8 as *const ::core::ffi::c_char,
    b"You can't be serious!\0" as *const u8 as *const ::core::ffi::c_char,
    b"The bird seemed unafraid at first, but as you approach it becomes\ndisturbed and you cannot catch it.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You can catch the bird, but you cannot carry it.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"There is nothing here with a lock!\0" as *const u8 as *const ::core::ffi::c_char,
    b"You aren't carrying it!\0" as *const u8 as *const ::core::ffi::c_char,
    b"The little bird attacks the green snake, and in an astounding flurry\ndrives the snake away.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You have no keys!\0" as *const u8 as *const ::core::ffi::c_char,
    b"It has no lock.\0" as *const u8 as *const ::core::ffi::c_char,
    b"I don't know how to lock or unlock such a thing.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"It was already locked.\0" as *const u8 as *const ::core::ffi::c_char,
    b"It was already unlocked.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is no way to get past the bear to unlock the chain, which is\nprobably just as well.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Nothing happens.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Where?\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is nothing here to attack.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The little bird is now dead.  Its body disappears.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Attacking the snake both doesn't work and is very dangerous.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You killed a little dwarf.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You attack a little dwarf, but he dodges out of the way.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"With what?  Your bare hands?\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is no way to go that direction.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Please stick to 1- and 2-word commands.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"OK\0" as *const u8 as *const ::core::ffi::c_char,
    b"You can't unlock the keys.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You have crawled around in some little holes and wound up back in the\nmain passage.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I don't know where the cave is, but hereabouts no stream can run on\nthe surface for long.  I would try the stream.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I need more detailed instructions to do that.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I can only tell you what you see as you move about and manipulate\nthings.  I cannot tell you where remote things are.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The ogre snarls and shoves you back.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
    b"Welcome to Adventure!!  Would you like instructions?\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Blasting requires dynamite.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Your feet are now wet.\0" as *const u8 as *const ::core::ffi::c_char,
    b"I think I just lost my appetite.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Thank you, it was delicious!\0" as *const u8 as *const ::core::ffi::c_char,
    b"Peculiar.  Nothing unexpected happens.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Your bottle is empty and the ground is wet.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You can't pour that.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Which way?\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sorry, but I no longer seem to remember how it was you got here.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You can't carry anything more.  You'll have to drop something first.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You can't go through a locked steel grate!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I believe what you want is right here with you.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You don't fit through a two-inch slit!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I respectfully suggest you go across the bridge instead of jumping.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"There is no way across the fissure.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You're not carrying anything.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You are currently holding the following:\0" as *const u8
        as *const ::core::ffi::c_char,
    b"It's not hungry (it's merely pinin' for the fjords).  Besides, you\nhave no bird seed.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The snake has now devoured your bird.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"There's nothing here it wants to eat (except perhaps you).\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You fool, dwarves eat only coal!  Now you've made him *REALLY* mad!!\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You have nothing in which to carry it.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Your bottle is already full.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is nothing here with which to fill the bottle.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Don't be ridiculous!\0" as *const u8 as *const ::core::ffi::c_char,
    b"The door is extremely rusty and refuses to open.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The plant indignantly shakes the oil off its leaves and asks, \"Water?\"\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The plant has exceptionally deep roots and cannot be pulled free.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The dwarves' knives vanish as they strike the walls of the cave.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Something you're carrying won't fit through the tunnel with you.\nYou'd best take inventory and drop something.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You can't fit this five-foot clam through that little passage!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You can't fit this five-foot oyster through that little passage!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I advise you to put down the oyster before opening it.  >WRENCH!<\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You don't have anything strong enough to open the clam.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You don't have anything strong enough to open the oyster.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"A glistening pearl falls out of the clam and rolls away.  Goodness,\nthis must really be an oyster.  (I never was very good at identifying\nbivalves.)  Whatever it is, it has now snapped shut again.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The oyster creaks open, revealing nothing but oyster inside.  It\npromptly snaps shut again.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You have crawled around in some little holes and found your way\nblocked by a recent cave-in.  You are now back in the main passage.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There are faint rustling noises from the darkness behind you.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Out from the shadows behind you pounces a bearded pirate!  \"Har, har,\"\nhe chortles, \"I'll just take all this booty and hide it away with me\nchest deep in the maze!\"  He snatches your treasure and vanishes into\nthe gloom.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"A sepulchral voice reverberating through the cave, says, \"Cave closing\nsoon.  All adventurers exit immediately through main office.\"\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"A mysterious recorded voice groans into life and announces:\n   \"This exit is closed.  Please leave via main office.\"\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"It looks as though you're dead.  Well, seeing as how it's so close to\nclosing time anyway, I think we'll just call it a day.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The sepulchral voice intones, \"The cave is now closed.\"  As the echoes\nfade, there is a blinding flash of light (and a small puff of orange\nsmoke). . . .    As your eyes refocus, you look around and find...\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There is a loud explosion, and a twenty-foot hole appears in the far\nwall, burying the dwarves in the rubble.  You march through the hole\nand find yourself in the main office, where a cheering band of\nfriendly elves carry the conquering adventurer off into the sunset.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There is a loud explosion, and a twenty-foot hole appears in the far\nwall, burying the snakes in the rubble.  A river of molten lava pours\nin through the hole, destroying everything in its path, including you!\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There is a loud explosion, and you are suddenly splashed across the\nwalls of the room.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The resulting ruckus has awakened the dwarves.  There are now several\nthreatening little dwarves in the room with you!  Most of them throw\nknives at you!  All of them get you!\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Oh, leave the poor unhappy bird alone.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I daresay whatever you want is around here somewhere.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You can't get there from here.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You are being followed by a very large, tame bear.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Now let's see you do it without suspending in mid-Adventure.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"There is nothing here with which to fill it.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The sudden change in temperature has delicately shattered the vase.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"It is beyond your power to do that.\0" as *const u8 as *const ::core::ffi::c_char,
    b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
    b"It is too far up for you to reach.\0" as *const u8 as *const ::core::ffi::c_char,
    b"You killed a little dwarf.  The body vanishes in a cloud of greasy\nblack smoke.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The shell is very strong and is impervious to attack.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"What's the matter, can't you read?  Now you'd best start over.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Well, that was remarkably pointless.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The axe bounces harmlessly off the dragon's thick scales.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The dragon looks rather nasty.  You'd best not try to get by.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The little bird attacks the green dragon, and in an astounding flurry\ngets burnt to a cinder.  The ashes blow away.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Okay, from now on I'll only describe a place in full the first time\nyou come to it.  To get the full description, say \"look\".\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Trolls are close relatives with the rocks and have skin as tough as\nthat of a rhinoceros.  The troll fends off your blows effortlessly.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The troll deftly catches the axe, examines it carefully, and tosses it\nback, declaring, \"Good workmanship, but it's not valuable enough.\"\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The troll catches your treasure and scurries away out of sight.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The troll refuses to let you cross.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is no longer any way across the chasm.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"With what?  Your bare hands?  Against *HIS* bear hands??\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The bear is confused; he only wants to be your friend.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"For crying out loud, the poor thing is already dead!\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The bear is still chained to the wall.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The chain is still locked.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The chain is now unlocked.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The chain is now locked.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There is nothing here to which the chain can be locked.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Do you want the hint?\0" as *const u8 as *const ::core::ffi::c_char,
    b"Gluttony is not one of the troll's vices.  Avarice, however, is.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Your lamp is getting dim.  You'd best start wrapping this up, unless\nyou can find some fresh batteries.  I seem to recall there's a vending\nmachine in the maze.  Bring some coins with you.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Your lamp has run out of power.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Please answer the question.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There are faint rustling noises from the darkness behind you.  As you\nturn toward them, the beam of your lamp falls across a bearded pirate.\nHe is carrying a large chest.  \"Shiver me timbers!\" he cries, \"I've\nbeen spotted!  I'd best hie meself off to the maze to hide me chest!\"\nWith that, he vanishes into the gloom.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Your lamp is getting dim.  You'd best go back for those batteries.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Your lamp is getting dim.  I'm taking the liberty of replacing the\nbatteries.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Your lamp is getting dim, and you're out of spare batteries.  You'd\nbest start wrapping this up.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You sift your fingers through the dust, but succeed only in\nobliterating the cryptic message.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Hmmm, this looks like a clue, which means it'll cost you 10 points to\nread it.  Should I go ahead and read it anyway?\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"It says, \"There is a way out of this place.  Do you need any more\ninformation to escape?  Sorry, but this initial hint is all you get.\"\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I'm afraid I don't understand.\0" as *const u8 as *const ::core::ffi::c_char,
    b"Your hand passes through it as though it weren't there.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You prod the nearest dwarf, who wakes up grumpily, takes one look at\nyou, curses, and grabs for his axe.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Is this acceptable?\0" as *const u8 as *const ::core::ffi::c_char,
    b"The ogre doesn't appear to be hungry.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The ogre, who despite his bulk is quite agile, easily dodges your\nattack.  He seems almost amused by your puny effort.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The ogre, distracted by your rush, is struck by the knife.  With a\nblood-curdling yell he turns and bounds after the dwarves, who flee\nin panic.  You are left alone in the room.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The ogre, distracted by your rush, is struck by the knife.  With a\nblood-curdling yell he turns and bounds after the dwarf, who flees\nin panic.  You are left alone in the room.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The bird flies about agitatedly for a moment.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The bird flies agitatedly about the cage.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The bird flies about agitatedly for a moment, then disappears through\nthe crack.  It reappears shortly, carrying in its beak a jade\nnecklace, which it drops at your feet.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You empty the bottle into the urn, which promptly ejects the water\nwith uncanny accuracy, squirting you directly between the eyes.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Your bottle is now empty and the urn is full of oil.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The urn is already full of oil.\0" as *const u8 as *const ::core::ffi::c_char,
    b"There's no way to get the oil out of the urn.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The urn is far too firmly embedded for your puny strength to budge it.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"As you rub the urn, there is a flash of light and a genie appears.\nHis aspect is stern as he advises: \"One who wouldst traffic in\nprecious stones must first learn to recognize the signals thereof.\"\nHe wrests the urn from the stone, leaving a small cavity.  Turning to\nface you again, he fixes you with a steely eye and intones: \"Caution!\"\nGenie and urn vanish in a cloud of amber smoke.  The smoke condenses\nto form a rare amber gemstone, resting in the cavity in the rock.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I suppose you collect doughnut holes, too?\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The gem fits easily into the cavity.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The Persian rug stiffens and rises a foot or so off the ground.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The Persian rug draped over your shoulder seems to wriggle for a\nmoment, but then subsides.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The Persian rug settles gently to the ground.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The rug hovers stubbornly where it is.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The rug does not appear inclined to cooperate.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"If you mean to use the Persian rug, it does not appear inclined to\ncooperate.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Though you flap your arms furiously, it is to no avail.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You board the Persian rug, which promptly whisks you across the chasm.\nYou have time for a fleeting glimpse of a two thousand foot drop to a\nmighty river; then you find yourself on the other side.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"The rug ferries you back across the chasm.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"All is silent.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The stream is gurgling placidly.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The wind whistles coldly past your ears.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The stream splashes loudly into the pool.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You are unable to make anything of the splashing noise.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You can hear the murmuring of the beanstalks and the snoring of the\ndwarves.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"A loud hissing emanates from the snake pit.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The air is filled with a dull rumbling sound.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The roar is quite loud here.\0" as *const u8 as *const ::core::ffi::c_char,
    b"The roaring is so loud that it drowns out all other sound.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"The bird eyes you suspiciously and flutters away.  A moment later you\nfeel something wet land on your head, but upon looking up you can see\nno sign of the culprit.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"There are only a few drops--not enough to carry.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"(Uh, y'know, that wasn't very bright.)\0" as *const u8
        as *const ::core::ffi::c_char,
    b"It's a pity you took so long about it.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"Upstream or downstream?\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
    b"The waters are crashing loudly against the shore.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"%d of them throw knives at you!\0" as *const u8 as *const ::core::ffi::c_char,
    b"%d of them get you!\0" as *const u8 as *const ::core::ffi::c_char,
    b"One of them gets you!\0" as *const u8 as *const ::core::ffi::c_char,
    b"None of them hits you!\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sorry, I don't know the word \"%s\".\0" as *const u8 as *const ::core::ffi::c_char,
    b"What do you want to do with the %s?\0" as *const u8 as *const ::core::ffi::c_char,
    b"I see no %s here.\0" as *const u8 as *const ::core::ffi::c_char,
    b"%s what?\0" as *const u8 as *const ::core::ffi::c_char,
    b"Okay, \"%s\".\0" as *const u8 as *const ::core::ffi::c_char,
    b"You have garnered %d out of a possible %d points, using %d turn%S.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I can suspend your Adventure for you so that you can resume later, but\nit will cost you 5 points.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"I am prepared to give you a hint, but it will cost you %d point%S.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"You scored %d out of a possible %d, using %d turn%S.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"To achieve the next higher rating, you need %d more point%S.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"To achieve the next higher rating would be a neat trick!\nCongratulations!!\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You just went off my scale!!\0" as *const u8 as *const ::core::ffi::c_char,
    b"To resume your Adventure, start a new game and then say \"RESUME\".\0" as *const u8
        as *const ::core::ffi::c_char,
    b"To resume an earlier Adventure, you must abandon the current one.\0" as *const u8
        as *const ::core::ffi::c_char,
    b"I'm sorry, but that Adventure was begun using Version %d.%d of the\nsave file format, and this program uses Version %d.%d.  You must find an instance\nusing that other version in order to resume that Adventure.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"Sorry, but the path twisted and turned so much that I can't figure\nout which way to go to get back.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"You don't have to say \"go\" every time; just specify a direction or, if\nit's nearby, name the place to which you wish to move.\0"
        as *const u8 as *const ::core::ffi::c_char,
    b"This command requires a numeric argument.\0" as *const u8
        as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut classes: [class_t; 11] = [
    class_t {
        threshold: 0 as ::core::ffi::c_int,
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
    class_t {
        threshold: 45 as ::core::ffi::c_int,
        message: b"You are obviously a rank amateur.  Better luck next time.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 120 as ::core::ffi::c_int,
        message: b"Your score qualifies you as a novice class adventurer.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 170 as ::core::ffi::c_int,
        message: b"You have achieved the rating: \"Experienced Adventurer\".\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 250 as ::core::ffi::c_int,
        message: b"You may now consider yourself a \"Seasoned Adventurer\".\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 320 as ::core::ffi::c_int,
        message: b"You have reached \"Junior Master\" status.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 375 as ::core::ffi::c_int,
        message: b"Your score puts you in Master Adventurer Class C.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 410 as ::core::ffi::c_int,
        message: b"Your score puts you in Master Adventurer Class B.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 426 as ::core::ffi::c_int,
        message: b"Your score puts you in Master Adventurer Class A.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 429 as ::core::ffi::c_int,
        message: b"All of Adventuredom gives tribute to you, Adventurer Grandmaster!\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    class_t {
        threshold: 9999 as ::core::ffi::c_int,
        message: b"'Adventuredom stands in awe -- you have now joined the ranks of the\n       W O R L D   C H A M P I O N   A D V E N T U R E R S !\nIt may interest you to know that the Dungeon-Master himself has, to\nmy knowledge, never achieved this threshold in fewer than 330 turns.'\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut turn_thresholds: [turn_threshold_t; 4] = [
    turn_threshold_t {
        threshold: 350 as ::core::ffi::c_int,
        point_loss: 2 as ::core::ffi::c_int,
        message: b"Tsk!  A wizard wouldn't have to take 350 turns.  This is going to cost\nyou a couple of points.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    turn_threshold_t {
        threshold: 500 as ::core::ffi::c_int,
        point_loss: 3 as ::core::ffi::c_int,
        message: b"500 turns?  That's another few points you've lost.\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    turn_threshold_t {
        threshold: 1000 as ::core::ffi::c_int,
        point_loss: 5 as ::core::ffi::c_int,
        message: b"Are you still at it?  Five points off for exceeding 1000 turns!\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    turn_threshold_t {
        threshold: 2500 as ::core::ffi::c_int,
        point_loss: 10 as ::core::ffi::c_int,
        message: b"Good grief, don't you *EVER* give up?  Do you realize you've spent\nover 2500 turns at this?  That's another ten points off, a total of\ntwenty points lost for taking so long.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut locations: [location_t; 185] = [
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in front of building.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are standing at the end of a road before a small brick building.\nAround you is a forest.  A small stream flows out of the building and\ndown a gully.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_GURGLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at hill in road.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You have walked up a hill, still in the forest.  The road slopes back\ndown the other side of the hill.  There is a building in the distance.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're inside building.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are inside a building, a well house for a large spring.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_GURGLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in valley.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in a valley in the forest beside a stream tumbling along a\nrocky bed.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_GURGLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at end of road.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"The road, which approaches from the east, ends here amid the trees.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at cliff.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"The forest thins out here to reveal a steep cliff.  There is no way\ndown, but a small ledge can be seen to the west across the chasm.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at slit in streambed.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"At your feet all the water of the stream splashes into a 2-inch slit\nin the rock.  Downstream the streambed is bare rock.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_GURGLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're outside grate.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in a 20-foot depression floored with bare dirt.  Set into the\ndirt is a strong steel grate mounted in concrete.  A dry streambed\nleads into the depression.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're below the grate.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a small chamber beneath a 3x3 steel grate to the surface.\nA low crawl over cobbles leads inward to the west.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in cobble crawl.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are crawling over cobbles in a low passage.  There is a dim light\nat the east end of the passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in debris room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a debris room filled with stuff washed in from the surface.\nA low wide passage with cobbles becomes plugged with mud and debris\nhere, but an awkward canyon leads upward and west.  In the mud someone\nhas scrawled, \"MAGIC WORD XYZZY\".\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in an awkward sloping east/west canyon.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in bird chamber.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a splendid chamber thirty feet high.  The walls are frozen\nrivers of orange stone.  An awkward canyon and a good passage exit\nfrom east and west sides of the chamber.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at top of small pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"At your feet is a small pit breathing traces of white mist.  An east\npassage ends here except for a small crack leading on.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Hall of Mists.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at one end of a vast hall stretching forward out of sight to\nthe west.  There are openings to either side.  Nearby, a wide stone\nstaircase leads downward.  The hall is filled with wisps of white mist\nswaying to and fro almost as if alive.  A cold wind blows up the\nstaircase.  There is a passage at the top of a dome behind you.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: WIND_WHISTLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The crack is far too small for you to follow.  At its widest it is\nbarely wide enough to admit your foot.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're on east bank of fissure.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the east bank of a fissure slicing clear across the hall.\nThe mist is quite thick here, and the fissure is too wide to jump.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in nugget-of-gold room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"This is a low room with a crude note on the wall.  The note says,\n\"You won't get it up the steps\".\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Hall of Mt King.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in the Hall of the Mountain King, with passages off in all\ndirections.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are at the bottom of the pit with a broken neck.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You didn't make it.\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The dome is unclimbable.\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at west end of Twopit Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the west end of the Twopit Room.  There is a large hole in\nthe wall above the pit at this end of the room.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in east pit.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at the bottom of the eastern pit in the Twopit Room.  There is\na small pool of oil in one corner of the pit.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in west pit.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at the bottom of the western pit in the Twopit Room.  There is\na large hole in the wall about 25 feet above you.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You clamber up the plant and scurry through the hole at the top.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're on west bank of fissure.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the west side of the fissure in the Hall of Mists.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in n/s passage above e/w passage.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a low n/s passage at a hole in the floor.  The hole goes\ndown to an e/w passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in the south side chamber.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in the west side chamber.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in the west side chamber of the Hall of the Mountain King.\nA passage continues west and up here.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You can't get by the snake.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at \"Y2\".\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in a large room, with a passage to the south, a passage to the\nwest, and a wall of broken rock to the east.  There is a large \"Y2\" on\na rock in the room's center.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a jumble of rock, with cracks everywhere.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at window on pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You're at a low window overlooking a huge pit, which extends up out of\nsight.  A floor is indistinctly visible over 50 feet below.  Traces of\nwhite mist cover the floor of the pit, becoming thicker to the right.\nMarks in the dust around the window would seem to indicate that\nsomeone has been here recently.  Directly across the pit from you and\n25 feet away there is a similar window looking into a lighted room.  A\nshadowy figure can be seen there peering back at you.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in dirty passage.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a dirty broken passage.  To the east is a crawl.  To the\nwest is a large passage.  Above you is a hole to another passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at brink of small pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the brink of a small clean climbable pit.  A crawl leads\nwest.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at bottom of pit with stream.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in the bottom of a small pit with a little stream, which\nenters and exits through tiny slits.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_GURGLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in dusty rock room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a large room full of dusty rocks.  There is a big hole in\nthe floor.  There are cracks everywhere, and a passage leading east.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You have crawled through a very low wide passage parallel to and north\nof the Hall of Mists.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at west end of Hall of Mists.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the west end of the Hall of Mists.  A low wide crawl\ncontinues west and another goes north.  To the south is a little\npassage 6 feet off the floor.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at brink of pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the brink of a thirty foot pit with a massive orange column\ndown one wall.  You could climb down here but you could not get back\nup.  The maze continues at this level.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You have crawled through a very low wide passage parallel to and north\nof the Hall of Mists.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at east end of long hall.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the east end of a very long hall apparently without side\nchambers.  To the east a low wide crawl slants up.  To the north a\nround two foot hole slants down.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at west end of long hall.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the west end of a very long featureless hall.  The hall\njoins up with a narrow north/south passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are at a crossover of a high n/s passage and a low e/w one.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at complex junction.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at a complex junction.  A low hands and knees passage from the\nnorth joins a higher crawl from the east to make a walking passage\ngoing west.  There is also a large room above.  The air is damp here.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: WIND_WHISTLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Bedquilt.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in Bedquilt, a long east/west passage with holes everywhere.\nTo explore at random select north, south, up, or down.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Swiss Cheese Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a room whose walls resemble Swiss cheese.  Obvious passages\ngo west, east, ne, and nw.  Part of the room is occupied by a large\nbedrock block.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at east end of Twopit Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the east end of the Twopit Room.  The floor here is\nlittered with thin rock slabs, which make it easy to descend the pits.\nThere is a path here bypassing the pits to connect passages from east\nand west.  There are holes all over, but the only big one is on the\nwall directly over the west pit where you can't get to it.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Slab Room.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in a large low circular chamber whose floor is an immense slab\nfallen from the ceiling (Slab Room).  East and west there once were\nlarge passages, but they are now filled with boulders.  Low small\npassages go north and south, and the south one quickly bends west\naround the boulders.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a secret n/s canyon above a large room.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a secret n/s canyon above a sizable passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at junction of three secret canyons.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a secret canyon at a junction of three canyons, bearing\nnorth, south, and se.  The north one is as tall as the other two\ncombined.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in large low room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a large low room.  Crawls lead north, se, and sw.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end crawl.\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in secret e/w canyon above tight canyon.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a secret canyon which here runs e/w.  It crosses over a\nvery tight canyon 15 feet below.  If you go down you may not be able\nto get back up.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are at a wide place in a very tight n/s canyon.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The canyon here becomes too tight to go further south.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a tall e/w canyon.  A low tight crawl goes 3 feet north and\nseems to open up.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The canyon runs into a mass of boulders -- dead end.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The stream flows out through a pair of 1 foot diameter sewer pipes.\nIt would be advisable to use the exit.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all alike.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in narrow corridor.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a long, narrow corridor stretching out of sight to the\nwest.  At the eastern end is a hole through which you can see a\nprofusion of leaves.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"There is nothing here to climb.  Use \"up\" or \"out\" to leave the pit.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You have climbed up the plant and out of the pit.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at steep incline above large room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the top of a steep incline above a large room.  You could\nclimb down here, but you would not be able to climb up.  There is a\npassage leading back to the north.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Giant Room.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in the Giant Room.  The ceiling here is too high up for your\nlamp to show it.  Cavernous passages lead east, north, and south.  On\nthe west wall is scrawled the inscription, \"FEE FIE FOE FOO\" [sic].\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"The passage here is blocked by a recent cave-in.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are at one end of an immense north/south passage.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: WIND_WHISTLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in cavern with waterfall.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a magnificent cavern with a rushing stream, which cascades\nover a sparkling waterfall into a roaring whirlpool which disappears\nthrough a hole in the floor.  Passages exit to the south and west.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_SPLASHES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Soft Room.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in the Soft Room.  The walls are covered with heavy curtains,\nthe floor with a thick pile carpet.  Moss covers the ceiling.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Oriental Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"This is the Oriental Room.  Ancient oriental cave drawings cover the\nwalls.  A gently sloping passage leads upward to the north, another\npassage leads se, and a hands and knees crawl leads west.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in misty cavern.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are following a wide path around the outer edge of a large cavern.\nFar below, through a heavy white mist, strange splashing noises can be\nheard.  The mist rises up through a fissure in the ceiling.  The path\nexits to the south and west.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: NO_MEANING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in alcove.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in an alcove.  A small nw path seems to widen after a short\ndistance.  An extremely tight tunnel leads east.  It looks like a very\ntight squeeze.  An eerie light can be seen at the other end.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Plover Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You're in a small chamber lit by an eerie green light.  An extremely\nnarrow tunnel exits to the west.  A dark corridor leads ne.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in dark-room.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You're in the dark-room.  A corridor leading south is the only exit.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in arched hall.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in an arched hall.  A coral passage once continued up and east\nfrom here, but is now blocked by debris.  The air smells of sea water.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Shell Room.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You're in a large room carved out of sedimentary rock.  The floor and\nwalls are littered with bits of shells embedded in the stone.  A\nshallow passage proceeds downward, and a somewhat steeper one leads\nup.  A low hands and knees passage enters from the south.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a long sloping corridor with ragged sharp walls.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a cul-de-sac about eight feet across.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in anteroom.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are in an anteroom leading to a large passage to the east.  Small\npassages go west and up.  The remnants of recent digging are evident.\nA sign in midair here says \"Cave under construction beyond this point.\nProceed at own risk.  [Witt Construction Company]\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisty little passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at Witt's End.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at Witt's End.  Passages lead off in *ALL* directions.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Mirror Canyon.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a north/south canyon about 25 feet across.  The floor is\ncovered by white mist seeping in from the north.  The walls extend\nupward for well over 100 feet.  Suspended from some unseen point far\nabove you, an enormous two-sided mirror is hanging parallel to and\nmidway between the canyon walls.  (The mirror is obviously provided\nfor the use of the dwarves who, as you know, are extremely vain.)  A\nsmall window can be seen in either wall, some fifty feet up.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: WIND_WHISTLES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at window on pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You're at a low window overlooking a huge pit, which extends up out of\nsight.  A floor is indistinctly visible over 50 feet below.  Traces of\nwhite mist cover the floor of the pit, becoming thicker to the left.\nMarks in the dust around the window would seem to indicate that\nsomeone has been here recently.  Directly across the pit from you and\n25 feet away there is a similar window looking into a lighted room.  A\nshadowy figure can be seen there peering back at you.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at top of stalactite.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"A large stalactite extends from the roof and almost reaches the floor\nbelow.  You could climb down it, and jump from it to the floor, but\nhaving done so you would be unable to reach it to climb back up.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a little maze of twisting passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at reservoir.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at the edge of a large underground reservoir.  An opaque cloud\nof white mist fills the room and rises rapidly upward.  The lake is\nfed by a stream, which tumbles out of a hole in the wall about 10 feet\noverhead and splashes noisily into the water somewhere within the\nmist.  There is a passage going back toward the south.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: STREAM_SPLASHES as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at ne end.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at the northeast end of an immense room, even larger than the\nGiant Room.  It appears to be a repository for the \"Adventure\"\nprogram.  Massive torches far overhead bathe the room with smoky\nyellow light.  Scattered about you can be seen a pile of bottles (all\nof them empty), a nursery of young beanstalks murmuring quietly, a bed\nof oysters, a bundle of black rods with rusty stars on their ends, and\na collection of brass lanterns.  Off to one side a great many dwarves\nare sleeping on the floor, snoring loudly.  A notice nearby reads: \"Do\nnot disturb the dwarves!\"  An immense mirror is hanging against one\nwall, and stretches to the other end of the room, where various other\nsundry objects can be glimpsed dimly in the distance.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: MURMURING_SNORING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at sw end.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are at the southwest end of the repository.  To one side is a pit\nfull of fierce green snakes.  On the other side is a row of small\nwicker cages, each of which contains a little sulking bird.  In one\ncorner is a bundle of black rods with rusty marks on their ends.  A\nlarge number of velvet pillows are scattered about on the floor.  A\nvast mirror stretches off to the northeast.  At your feet is a large\nsteel grate, next to which is a sign that reads, \"Treasure Vault.\nKeys in main office.\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SNAKES_HISSING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're on sw side of chasm.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on one side of a large, deep chasm.  A heavy white mist rising\nup from below obscures all view of the far side.  A sw path leads away\nfrom the chasm into a winding corridor.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in sloping corridor.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a long winding corridor sloping out of sight in both\ndirections.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a secret canyon which exits to the north and east.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a secret canyon which exits to the north and east.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a secret canyon which exits to the north and east.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're on ne side of chasm.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the far side of the chasm.  A ne path leads away from the\nchasm on this side.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in corridor.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You're in a long east/west corridor.  A faint rumbling noise can be\nheard in the distance.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: DULL_RUMBLING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at fork in path.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"The path forks here.  The left fork leads northeast.  A dull rumbling\nseems to get louder in that direction.  The right fork leads southeast\ndown a gentle slope.  The main corridor enters from the west.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: DULL_RUMBLING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at junction with warm walls.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"The walls are quite warm here.  From the north can be heard a steady\nroar, so loud that the entire cave seems to be trembling.  Another\npassage leads south, and a low crawl goes east.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: LOUD_ROAR as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at breath-taking view.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on the edge of a breath-taking view.  Far below you is an\nactive volcano, from which great gouts of molten lava come surging\nout, cascading back down into the depths.  The glowing rock fills the\nfarthest reaches of the cavern with a blood-red glare, giving every-\nthing an eerie, macabre appearance.  The air is filled with flickering\nsparks of ash and a heavy smell of brimstone.  The walls are hot to\nthe touch, and the thundering of the volcano drowns out all other\nsounds.  Embedded in the jagged roof far overhead are myriad twisted\nformations composed of pure white alabaster, which scatter the murky\nlight into sinister apparitions upon the walls.  To one side is a deep\ngorge, filled with a bizarre chaos of tortured rock which seems to\nhave been crafted by the devil himself.  An immense river of fire\ncrashes out from the depths of the volcano, burns its way through the\ngorge, and plummets into a bottomless pit far off to your left.  To\nthe right, an immense geyser of blistering steam erupts continuously\nfrom a barren island in the center of a sulfurous lake, which bubbles\nominously.  The far right wall is aflame with an incandescence of its\nown, which lends an additional infernal splendor to the already\nhellish scene.  A dark, foreboding passage exits to the south.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: TOTAL_ROAR as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: true_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Chamber of Boulders.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are in a small chamber filled with large boulders.  The walls are\nvery warm, causing the air in the room to be almost stifling from the\nheat.  The only exit is a crawl heading west, through which is coming\na low rumbling.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: DULL_RUMBLING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in limestone passage.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are walking along a gently sloping north/south passage lined with oddly shaped limestone formations.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in front of Barren Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are standing at the entrance to a large, barren room.  A notice\nabove the entrance reads:  \"Caution!  Bear in room!\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're in Barren Room.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are inside a barren room.  The center of the room is completely\nempty except for some dust.  Marks in the dust lead away toward the\nfar end of the room.  The only exit is the way you came in.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of twisting little passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a little maze of twisty passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a twisting maze of little passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a twisting little maze of passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a twisty little maze of passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a twisty maze of little passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a little twisty maze of passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of little twisting passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a maze of little twisty passages, all different.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Dead end\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a long, rough-hewn, north/south corridor.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"There is no way to go that direction.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in a large chamber with passages to the west and north.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are in the ogre's storeroom.  The only exit is to the south.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are wandering aimlessly through the forest.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're on ledge.\0" as *const u8 as *const ::core::ffi::c_char,
            big: b"You are on a small ledge on one face of a sheer cliff.  There are no\npaths away from the ledge.  Across the chasm is a small clearing\nsurrounded by forest.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at bottom of reservoir.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are walking across the bottom of the reservoir.  Walls of water\nrear up on either side.  The roar of the water cascading past is\nnearly deafening, and the mist is so thick you can barely see.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: TOTAL_ROAR as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: true_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're north of reservoir.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the northern edge of the reservoir.  A northwest passage\nleads sharply up from here.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: WATERS_CRASHING as ::core::ffi::c_int as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are scrambling along a treacherously steep, rocky passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are on a very steep incline, which widens at it goes upward.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at base of cliff.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are at the base of a nearly vertical cliff.  There are some\nslim footholds which would enable you to climb up, but it looks\nextremely dangerous.  Here at the base of the cliff lie the remains\nof several earlier adventurers who apparently failed to make it.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You are climbing along a nearly vertical cliff.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Just as you reach the top, your foot slips on a loose rock and you\ntumble several hundred feet to join the other unlucky adventurers.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"Just as you reach the top, your foot slips on a loose rock and you\nmake one last desperate grab.  Your luck holds, as does your grip.\nWith an enormous heave, you lift yourself to the ledge above.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: b"You're at top of cliff.\0" as *const u8
                as *const ::core::ffi::c_char,
            big: b"You are on a small ledge at the top of a nearly vertical cliff.\nThere is a low crawl leading off to the northeast.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"You have reached a dead end.\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b"There is now one more gruesome aspect to the spectacular vista.\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
    location_t {
        description: descriptions_t {
            small: ::core::ptr::null::<::core::ffi::c_char>(),
            big: b">>Foof!<<\0" as *const u8 as *const ::core::ffi::c_char,
        },
        sound: SILENT as ::core::ffi::c_long,
        loud: false_0 != 0,
    },
];
#[no_mangle]
pub static mut objects: [object_t; 70] = [
    object_t {
        words: string_group_t {
            strs: ::core::ptr::null::<*const ::core::ffi::c_char>()
                as *mut *const ::core::ffi::c_char,
            n: 0 as ::core::ffi::c_int,
        },
        inventory: ::core::ptr::null::<::core::ffi::c_char>(),
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: LOC_NOWHERE as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"keys\0" as *const u8 as *const ::core::ffi::c_char,
                b"key\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Set of keys\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BUILDING as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There are some keys on the ground here.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"lamp\0" as *const u8 as *const ::core::ffi::c_char,
                b"lante\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Brass lantern\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BUILDING as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a shiny brass lamp nearby.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a lamp shining nearby.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"Your lamp is now off.\0" as *const u8 as *const ::core::ffi::c_char,
            b"Your lamp is now on.\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"grate\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*grate\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_GRATE as ::core::ffi::c_int,
        fixd: LOC_BELOWGRATE as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"The grate is locked.\0" as *const u8 as *const ::core::ffi::c_char,
            b"The grate is open.\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The grate is now locked.\0" as *const u8 as *const ::core::ffi::c_char,
            b"The grate is now unlocked.\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"cage\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Wicker cage\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_COBBLE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a small wicker cage discarded nearby.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"rod\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Black rod\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_DEBRIS as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A three foot black rod with a rusty star on an end lies nearby.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"rod\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Black rod\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A three foot black rod with a rusty mark on an end lies nearby.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"steps\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*steps\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_PITTOP as ::core::ffi::c_int,
        fixd: LOC_MISTHALL as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"Rough stone steps lead down the pit.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Rough stone steps lead up the dome.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"bird\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Little bird in cage\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BIRD as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A cheerful little bird is sitting here singing.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a little bird in the cage.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"A cheerful little bird is sitting here singing.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The bird's singing is quite melodious.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The bird does not seem inclined to sing while in the cage.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"It almost seems as though the bird is trying to tell you something.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"To your surprise, you can understand the bird''s chirping; it is\nsinging about the joys of its forest home.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The bird does not seem inclined to sing while in the cage.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The bird is singing to you in gratitude for your having returned it to\nits home.  In return, it informs you of a magic word which it thinks\nyou may find useful somewhere near the Hall of Mists.  The magic word\nchanges frequently, but for now the bird believes it is \"%s\".  You\nthank the bird for this information, and it flies off into the forest.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"door\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*rusty door\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_IMMENSE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"The way north is barred by a massive, rusty, iron door.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The way north leads through a massive, rusty, iron door.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The hinges are quite thoroughly rusted now and won't budge.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The oil has freed up the hinges so that the door will now move,\nalthough it requires some effort.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"pillo\0" as *const u8 as *const ::core::ffi::c_char,
                b"velve\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Velvet pillow\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SOFTROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A small velvet pillow lies on the floor.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"snake\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*snake\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_KINGHALL as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"A huge green fierce snake bars the way!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The snake is hissing venomously.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"fissu\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*fissure\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_EASTBANK as ::core::ffi::c_int,
        fixd: LOC_WESTBANK as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"A crystal bridge spans the fissure.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The crystal bridge has vanished!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"A crystal bridge now spans the fissure.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"table\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*stone tablet\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_DARKROOM as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"A massive stone tablet embedded in the wall reads:\n\"Congratulations on bringing light into the dark-room!\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"\"Congratulations on bringing light into the dark-room!\"\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"clam\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Giant clam  >GRUNT!<\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SHELLROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is an enormous clam here with its shell tightly closed.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The clam is as tight-mouthed as a, er, clam.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"oyste\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Giant oyster  >GROAN!<\0" as *const u8
            as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is an enormous oyster here with its shell tightly closed.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"Interesting.  There seems to be something written on the underside of\nthe oyster.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"Even though it's an oyster, the critter's as tight-mouthed as a clam.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"It says the same thing it did before.  Hm, maybe it's a pun?\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"magaz\0" as *const u8 as *const ::core::ffi::c_char,
                b"issue\0" as *const u8 as *const ::core::ffi::c_char,
                b"spelu\0" as *const u8 as *const ::core::ffi::c_char,
                b"\"spel\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 4 as ::core::ffi::c_int,
        },
        inventory: b"\"Spelunker Today\"\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_ANTEROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There are a few recent issues of \"Spelunker Today\" magazine here.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"I'm afraid the magazine is written in dwarvish.  But pencilled on one\ncover you see, \"Please leave the magazines at the construction site.\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"dwarf\0" as *const u8 as *const ::core::ffi::c_char,
                b"dwarv\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: ::core::ptr::null::<::core::ffi::c_char>(),
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"knife\0" as *const u8 as *const ::core::ffi::c_char,
                b"knive\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: ::core::ptr::null::<::core::ffi::c_char>(),
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"food\0" as *const u8 as *const ::core::ffi::c_char,
                b"ratio\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Tasty food\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BUILDING as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is food here.\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"bottl\0" as *const u8 as *const ::core::ffi::c_char,
                b"jar\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Small bottle\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BUILDING as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a bottle of water here.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is an empty bottle here.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a bottle of oil here.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"Your bottle is now full of water.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The bottle of water is now empty.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Your bottle is now full of oil.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"water\0" as *const u8 as *const ::core::ffi::c_char,
                b"h2o\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Water in the bottle\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"oil\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Oil in the bottle\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"mirro\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*mirror\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_MIRRORCANYON as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"You strike the mirror a resounding blow, whereupon it shatters into a\nmyriad tiny fragments.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"plant\0" as *const u8 as *const ::core::ffi::c_char,
                b"beans\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"*plant\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_WESTPIT as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a tiny little plant in the pit, murmuring \"water, water, ...\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"There is a 12-foot-tall beanstalk stretching up out of the pit,\nbellowing \"WATER!! WATER!!\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"There is a gigantic beanstalk stretching all the way up to the hole.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The plant continues to ask plaintively for water.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The plant continues to demand water.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The plant now maintains a contented silence.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"You've over-watered the plant!  It's shriveling up!  And now . . .\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The plant spurts into furious growth for a few seconds.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The plant grows explosively, almost filling the bottom of the pit.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"plant\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*phony plant\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_WESTEND as ::core::ffi::c_int,
        fixd: LOC_EASTEND as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"The top of a 12-foot-tall beanstalk is poking out of the west pit.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"There is a huge beanstalk growing out of the west pit up to the hole.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"stala\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*stalactite\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_TOPSTALACTITE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [b"\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"shado\0" as *const u8 as *const ::core::ffi::c_char,
                b"figur\0" as *const u8 as *const ::core::ffi::c_char,
                b"windo\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        inventory: b"*shadowy figure and/or window\0" as *const u8
            as *const ::core::ffi::c_char,
        plac: LOC_WINDOW1 as ::core::ffi::c_int,
        fixd: LOC_WINDOW2 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"The shadowy figure seems to be trying to attract your attention.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"axe\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Dwarf's axe\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a little axe here.\0" as *const u8 as *const ::core::ffi::c_char,
            b"There is a little axe lying beside the bear.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"The axe misses and lands near the bear where you can't get at it.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"drawi\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*cave drawings\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_ORIENTAL as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"pirat\0" as *const u8 as *const ::core::ffi::c_char,
                b"genie\0" as *const u8 as *const ::core::ffi::c_char,
                b"djinn\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        inventory: b"*pirate/genie\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"drago\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*dragon\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SECRET4 as ::core::ffi::c_int,
        fixd: LOC_SECRET6 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A huge green fierce dragon bars the way!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The blood-specked body of a huge green dead dragon lies to one side.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The body of a huge green dead dragon is lying off to one side.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The dragon's ominous hissing does not bode well for you.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The dragon is, not surprisingly, silent.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The dragon is, not surprisingly, silent.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"Congratulations!  You have just vanquished a dragon with your bare\nhands!  (Unbelievable, isn't it?)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"Your head buzzes strangely for a moment.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"chasm\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*chasm\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SWCHASM as ::core::ffi::c_int,
        fixd: LOC_NECHASM as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A rickety wooden bridge extends across the chasm, vanishing into the\nmist.  A notice posted on the bridge reads, \"Stop! Pay troll!\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The wreckage of a bridge (and a dead bear) can be seen at the bottom\nof the chasm.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"Just as you reach the other side, the bridge buckles beneath the\nweight of the bear, which was still following you around.  You\nscrabble desperately for support, but as the bridge collapses you\nstumble back and fall into the chasm.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"troll\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*troll\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SWCHASM as ::core::ffi::c_int,
        fixd: LOC_NECHASM as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"A burly troll stands by the bridge and insists you throw him a\ntreasure before you may cross.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The troll steps out from beneath the bridge and blocks your way.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The troll sounds quite adamant in his demand for a treasure.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"The troll sounds quite adamant in his demand for a treasure.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"The bear lumbers toward the troll, who lets out a startled shriek and\nscurries away.  The bear soon gives up the pursuit and wanders back.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"troll\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*phony troll\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: LOC_NOWHERE as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"The troll is nowhere to be seen.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"bear\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: ::core::ptr::null::<::core::ffi::c_char>(),
        plac: LOC_BARRENROOM as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a ferocious cave bear eyeing you from the far end of the room!\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"There is a gentle cave bear sitting placidly in one corner.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a contented-looking bear wandering about nearby.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"The bear eagerly wolfs down your food, after which he seems to calm\ndown considerably and even becomes rather friendly.\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"messa\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*message in second maze\0" as *const u8
            as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a message scrawled in the dust in a flowery script, reading:\n\"This is not the maze where the pirate leaves his treasure chest.\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"\"This is not the maze where the pirate leaves his treasure chest.\"\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"volca\0" as *const u8 as *const ::core::ffi::c_char,
                b"geyse\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"*volcano and/or geyser\0" as *const u8
            as *const ::core::ffi::c_char,
        plac: LOC_BREATHTAKING as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"machi\0" as *const u8 as *const ::core::ffi::c_char,
                b"vendi\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"*vending machine\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_DEADEND13 as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"There is a massive and somewhat battered vending machine here.  The\ninstructions on it read: \"Drop coins here to receive fresh batteries.\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"There is a massive vending machine here, swung back to reveal a\nsouthward passage.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"\"Drop coins here to receive fresh batteries.\"\0" as *const u8
                as *const ::core::ffi::c_char,
            b"\"Drop coins here to receive fresh batteries.\"\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [
            b"The vending machine swings back to block the passage.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"As you strike the vending machine, it pivots backward along with a\nsection of wall, revealing a dark passage leading south.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"batte\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Batteries\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"There are fresh batteries here.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Some worn-out batteries have been discarded nearby.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"carpe\0" as *const u8 as *const ::core::ffi::c_char,
                b"moss\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"*carpet and/or moss and/or curtains\0" as *const u8
            as *const ::core::ffi::c_char,
        plac: LOC_SOFTROOM as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"ogre\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*ogre\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_LARGE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"A formidable ogre bars the northern exit.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [
            b"The ogre is apparently the strong, silent type.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"urn\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*urn\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_CLIFF as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"A small urn is embedded in the rock.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"A small urn full of oil is embedded in the rock.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"A small oil flame extrudes from an urn embedded in the rock.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The urn is empty and will not light.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The urn is now dark.\0" as *const u8 as *const ::core::ffi::c_char,
            b"The urn is now lit.\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"cavit\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*cavity\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"There is a small urn-shaped cavity in the rock.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"blood\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*blood\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [b"\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"reser\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*reservoir\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_RESERVOIR as ::core::ffi::c_int,
        fixd: LOC_RESNORTH as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"The waters have parted to form a narrow path across the reservoir.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The waters crash together again.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The waters have parted to form a narrow path across the reservoir.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"appen\0" as *const u8 as *const ::core::ffi::c_char,
                b"lepor\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Leporine appendage\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_FOREST22 as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: false_0 != 0,
        descriptions: [
            b"Your keen eye spots a severed leporine appendage lying on the ground.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"mud\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*mud\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_DEBRIS as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [b"\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [b"\"MAGIC WORD XYZZY\"\0" as *const u8 as *const ::core::ffi::c_char]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"note\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*note\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NUGGET as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [b"\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
            as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"\"You won't get it up the steps\"\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"sign\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"*sign\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_ANTEROOM as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: false_0 != 0,
        descriptions: [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [
            b"Cave under construction beyond this point.\n           Proceed at own risk.\n       [Witt Construction Company]\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"\"Treasure Vault.  Keys in main office.\"\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"gold\0" as *const u8 as *const ::core::ffi::c_char,
                b"nugge\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Large gold nugget\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NUGGET as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a large sparkling nugget of gold here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"diamo\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Several diamonds\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_WESTBANK as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There are diamonds here!\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"silve\0" as *const u8 as *const ::core::ffi::c_char,
                b"bars\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Bars of silver\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_FLOORHOLE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There are bars of silver here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"jewel\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Precious jewelry\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SOUTHSIDE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is precious jewelry here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"coins\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Rare coins\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_WESTSIDE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There are many coins here!\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"chest\0" as *const u8 as *const ::core::ffi::c_char,
                b"box\0" as *const u8 as *const ::core::ffi::c_char,
                b"treas\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        inventory: b"Treasure chest\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"The pirate's treasure chest is here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"eggs\0" as *const u8 as *const ::core::ffi::c_char,
                b"egg\0" as *const u8 as *const ::core::ffi::c_char,
                b"nest\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        inventory: b"Golden eggs\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_GIANTROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a large nest here, full of golden eggs!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The nest of golden eggs has vanished!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"Done!\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"tride\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Jeweled trident\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_WATERFALL as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a jewel-encrusted trident here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"vase\0" as *const u8 as *const ::core::ffi::c_char,
                b"ming\0" as *const u8 as *const ::core::ffi::c_char,
                b"shard\0" as *const u8 as *const ::core::ffi::c_char,
                b"potte\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 4 as ::core::ffi::c_int,
        },
        inventory: b"Ming vase\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_ORIENTAL as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a delicate, precious, ming vase here!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The floor is littered with worthless shards of pottery.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The floor is littered with worthless shards of pottery.\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [
            b"The vase is now resting, delicately, on a velvet pillow.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The ming vase drops with a delicate crash.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"You have taken the vase and hurled it delicately to the ground.\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"emera\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Egg-sized emerald\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_PLOVER as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is an emerald here the size of a plover's egg!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is an emerald resting in a small cavity in the rock!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"plati\0" as *const u8 as *const ::core::ffi::c_char,
                b"pyram\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Platinum pyramid\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_DARKROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a platinum pyramid here, 8 inches on a side!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"pearl\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Glistening pearl\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"Off to one side lies a glistening pearl!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"rug\0" as *const u8 as *const ::core::ffi::c_char,
                b"persi\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Persian rug\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_SECRET4 as ::core::ffi::c_int,
        fixd: LOC_SECRET6 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a Persian rug spread out on the floor!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The dragon is sprawled out on a Persian rug!!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a Persian rug here, hovering in mid-air!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"spice\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Rare spices\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BOULDERS2 as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There are rare spices here!\0" as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"chain\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Golden chain\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_BARRENROOM as ::core::ffi::c_int,
        fixd: -(1 as ::core::ffi::c_int),
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a golden chain lying in a heap on the floor!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"The bear is locked to the wall with a golden chain!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a golden chain locked to the wall!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"ruby\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Giant ruby\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_STOREROOM as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is an enormous ruby here!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a ruby resting in a small cavity in the rock!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"jade\0" as *const u8 as *const ::core::ffi::c_char,
                b"neckl\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Jade necklace\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"A precious jade necklace has been dropped here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"amber\0" as *const u8 as *const ::core::ffi::c_char,
                b"gemst\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Amber gemstone\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_NOWHERE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a rare amber gemstone here!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is an amber gemstone resting in a small cavity in the rock!\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [b"sapph\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        inventory: b"Star sapphire\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_LEDGE as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"A brilliant blue star sapphire is here!\0" as *const u8
                as *const ::core::ffi::c_char,
            b"There is a star sapphire resting in a small cavity in the rock!\0"
                as *const u8 as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
    object_t {
        words: string_group_t {
            strs: [
                b"ebony\0" as *const u8 as *const ::core::ffi::c_char,
                b"statu\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        inventory: b"Ebony statuette\0" as *const u8 as *const ::core::ffi::c_char,
        plac: LOC_REACHDEAD as ::core::ffi::c_int,
        fixd: 0 as ::core::ffi::c_int,
        is_treasure: true_0 != 0,
        descriptions: [
            b"There is a richly-carved ebony statuette here!\0" as *const u8
                as *const ::core::ffi::c_char,
        ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
        sounds: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        texts: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
        changes: [::core::ptr::null::<::core::ffi::c_char>()].as_ptr()
            as *mut *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut obituaries: [obituary_t; 3] = [
    obituary_t {
        query: b"Oh dear, you seem to have gotten yourself killed.  I might be able to\nhelp you out, but I've never really done this before.  Do you want me\nto try to reincarnate you?\0"
            as *const u8 as *const ::core::ffi::c_char,
        yes_response: b"All right.  But don't blame me if something goes wr......\n                    --- POOF!! ---\nYou are engulfed in a cloud of orange smoke.  Coughing and gasping,\nyou emerge from the smoke and find....\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    obituary_t {
        query: b"You clumsy oaf, you've done it again!  I don't know how long I can\nkeep this up.  Do you want me to try reincarnating you again?\0"
            as *const u8 as *const ::core::ffi::c_char,
        yes_response: b"Okay, now where did I put my orange smoke?....  >POOF!<\nEverything disappears in a dense cloud of orange smoke.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    obituary_t {
        query: b"Now you've really done it!  I'm out of orange smoke!  You don't expect\nme to do a decent reincarnation without any orange smoke, do you?\0"
            as *const u8 as *const ::core::ffi::c_char,
        yes_response: b"Okay, if you're so smart, do it yourself!  I'm leaving!\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut hints: [hint_t; 10] = [
    hint_t {
        number: 1 as ::core::ffi::c_int,
        turns: 4 as ::core::ffi::c_int,
        penalty: 2 as ::core::ffi::c_int,
        question: b"Are you trying to get into the cave?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"The grate is very solid and has a hardened steel lock.  You cannot\nenter without a key, and there are no keys nearby.  I would recommend\nlooking elsewhere for the keys.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 2 as ::core::ffi::c_int,
        turns: 5 as ::core::ffi::c_int,
        penalty: 2 as ::core::ffi::c_int,
        question: b"Are you trying to catch the bird?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"Something about you seems to be frightening the bird.  Perhaps you\nmight figure out what it is.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 3 as ::core::ffi::c_int,
        turns: 8 as ::core::ffi::c_int,
        penalty: 2 as ::core::ffi::c_int,
        question: b"Are you trying to somehow deal with the snake?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"You can't kill the snake, or drive it away, or avoid it, or anything\nlike that.  There is a way to get by, but you don't have the necessary\nresources right now.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 4 as ::core::ffi::c_int,
        turns: 75 as ::core::ffi::c_int,
        penalty: 4 as ::core::ffi::c_int,
        question: b"Do you need help getting out of the maze?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"You can make the passages look less alike by dropping things.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 5 as ::core::ffi::c_int,
        turns: 25 as ::core::ffi::c_int,
        penalty: 5 as ::core::ffi::c_int,
        question: b"Are you trying to explore beyond the plover room?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"There is a way to explore that region without having to worry about\nfalling into a pit.  None of the objects available is immediately\nuseful in discovering the secret.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 6 as ::core::ffi::c_int,
        turns: 20 as ::core::ffi::c_int,
        penalty: 3 as ::core::ffi::c_int,
        question: b"Do you need help getting out of here?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"Don't go west.\n\0" as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 7 as ::core::ffi::c_int,
        turns: 8 as ::core::ffi::c_int,
        penalty: 2 as ::core::ffi::c_int,
        question: b"Are you wondering what to do here?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"This section is quite advanced.  Find the cave first.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 8 as ::core::ffi::c_int,
        turns: 25 as ::core::ffi::c_int,
        penalty: 2 as ::core::ffi::c_int,
        question: b"Would you like to be shown out of the forest?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"Go east ten times.  If that doesn't get you out, then go south, then\nwest twice, then south.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 9 as ::core::ffi::c_int,
        turns: 10 as ::core::ffi::c_int,
        penalty: 4 as ::core::ffi::c_int,
        question: b"Do you need help dealing with the ogre?\0" as *const u8
            as *const ::core::ffi::c_char,
        hint: b"There is nothing the presence of which will prevent you from defeating\nhim; thus it can't hurt to fetch everything you possibly can.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
    hint_t {
        number: 10 as ::core::ffi::c_int,
        turns: 1 as ::core::ffi::c_int,
        penalty: 4 as ::core::ffi::c_int,
        question: b"You're missing only one other treasure.  Do you need help finding it?\0"
            as *const u8 as *const ::core::ffi::c_char,
        hint: b"Once you've found all the other treasures, it is no longer possible to\nlocate the one you're now missing.\0"
            as *const u8 as *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut conditions: [::core::ffi::c_long; 185] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID
        | (1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE | (1 as ::core::ffi::c_int) << COND_LIT)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID
        | (1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID
        | (1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE | (1 as ::core::ffi::c_int) << COND_LIT)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HCLIFF) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID
        | (1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HCAVE
        | (1 as ::core::ffi::c_int) << COND_HJADE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_LIT) as ::core::ffi::c_long,
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_HBIRD) as ::core::ffi::c_long,
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HJADE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HSNAKE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID
        | (1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_OILY) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HJADE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HMAZE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HMAZE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HDARK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HDARK) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HDARK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_HWITT) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HJADE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_LIT)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_LIT)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_DEEP
        | (1 as ::core::ffi::c_int) << COND_HJADE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_NOARRR | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_NOBACK)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP | (1 as ::core::ffi::c_int) << COND_HOGRE)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FOREST
        | (1 as ::core::ffi::c_int) << COND_NOBACK
        | (1 as ::core::ffi::c_int) << COND_LIT
        | (1 as ::core::ffi::c_int) << COND_HWOODS) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE | (1 as ::core::ffi::c_int) << COND_LIT)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_FLUID | (1 as ::core::ffi::c_int) << COND_DEEP)
        as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_ABOVE) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
    ((1 as ::core::ffi::c_int) << COND_DEEP) as ::core::ffi::c_long,
];
#[no_mangle]
pub static mut motions: [motion_t; 76] = [
    motion_t {
        words: string_group_t {
            strs: ::core::ptr::null::<*const ::core::ffi::c_char>()
                as *mut *const ::core::ffi::c_char,
            n: 0 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: ::core::ptr::null::<*const ::core::ffi::c_char>()
                as *mut *const ::core::ffi::c_char,
            n: 0 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"road\0" as *const u8 as *const ::core::ffi::c_char,
                b"hill\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"enter\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"upstr\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"downs\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"fores\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"forwa\0" as *const u8 as *const ::core::ffi::c_char,
                b"conti\0" as *const u8 as *const ::core::ffi::c_char,
                b"onwar\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"back\0" as *const u8 as *const ::core::ffi::c_char,
                b"retur\0" as *const u8 as *const ::core::ffi::c_char,
                b"retre\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"valle\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"stair\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"out\0" as *const u8 as *const ::core::ffi::c_char,
                b"outsi\0" as *const u8 as *const ::core::ffi::c_char,
                b"exit\0" as *const u8 as *const ::core::ffi::c_char,
                b"leave\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 4 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"build\0" as *const u8 as *const ::core::ffi::c_char,
                b"house\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"gully\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"strea\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"fork\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"bed\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"crawl\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"cobbl\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"inwar\0" as *const u8 as *const ::core::ffi::c_char,
                b"insid\0" as *const u8 as *const ::core::ffi::c_char,
                b"in\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"surfa\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                b"nowhe\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"dark\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"passa\0" as *const u8 as *const ::core::ffi::c_char,
                b"tunne\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"low\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"canyo\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"awkwa\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"giant\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"view\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"upwar\0" as *const u8 as *const ::core::ffi::c_char,
                b"up\0" as *const u8 as *const ::core::ffi::c_char,
                b"u\0" as *const u8 as *const ::core::ffi::c_char,
                b"above\0" as *const u8 as *const ::core::ffi::c_char,
                b"ascen\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 5 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"d\0" as *const u8 as *const ::core::ffi::c_char,
                b"downw\0" as *const u8 as *const ::core::ffi::c_char,
                b"down\0" as *const u8 as *const ::core::ffi::c_char,
                b"desce\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 4 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"pit\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"outdo\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"crack\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"steps\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"dome\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"left\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"right\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"hall\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"jump\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"barre\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"over\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"acros\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"east\0" as *const u8 as *const ::core::ffi::c_char,
                b"e\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"west\0" as *const u8 as *const ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"north\0" as *const u8 as *const ::core::ffi::c_char,
                b"n\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"south\0" as *const u8 as *const ::core::ffi::c_char,
                b"s\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"ne\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"se\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"sw\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"nw\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"debri\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"hole\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"wall\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"broke\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"y2\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"climb\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"l\0" as *const u8 as *const ::core::ffi::c_char,
                b"x\0" as *const u8 as *const ::core::ffi::c_char,
                b"look\0" as *const u8 as *const ::core::ffi::c_char,
                b"exami\0" as *const u8 as *const ::core::ffi::c_char,
                b"touch\0" as *const u8 as *const ::core::ffi::c_char,
                b"descr\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 6 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"floor\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"room\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"slit\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"slab\0" as *const u8 as *const ::core::ffi::c_char,
                b"slabr\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"xyzzy\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"depre\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"entra\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"plugh\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"secre\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"cave\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"cross\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"bedqu\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"plove\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"orien\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"caver\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"shell\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [b"reser\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
    },
    motion_t {
        words: string_group_t {
            strs: [
                b"main\0" as *const u8 as *const ::core::ffi::c_char,
                b"offic\0" as *const u8 as *const ::core::ffi::c_char,
            ]
            .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
    },
];
#[no_mangle]
pub static mut actions: [action_t; 58] = [
    action_t {
        words: string_group_t {
            strs: ::core::ptr::null::<*const ::core::ffi::c_char>()
                as *mut *const ::core::ffi::c_char,
            n: 0 as ::core::ffi::c_int,
        },
        message: ::core::ptr::null::<::core::ffi::c_char>(),
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"g\0" as *const u8 as *const ::core::ffi::c_char,
                b"carry\0" as *const u8 as *const ::core::ffi::c_char,
                b"take\0" as *const u8 as *const ::core::ffi::c_char,
                b"keep\0" as *const u8 as *const ::core::ffi::c_char,
                b"catch\0" as *const u8 as *const ::core::ffi::c_char,
                b"steal\0" as *const u8 as *const ::core::ffi::c_char,
                b"captu\0" as *const u8 as *const ::core::ffi::c_char,
                b"get\0" as *const u8 as *const ::core::ffi::c_char,
                b"tote\0" as *const u8 as *const ::core::ffi::c_char,
                b"snarf\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 10 as ::core::ffi::c_int,
        },
        message: b"You are already carrying it!\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"drop\0" as *const u8 as *const ::core::ffi::c_char,
                b"relea\0" as *const u8 as *const ::core::ffi::c_char,
                b"free\0" as *const u8 as *const ::core::ffi::c_char,
                b"disca\0" as *const u8 as *const ::core::ffi::c_char,
                b"dump\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 5 as ::core::ffi::c_int,
        },
        message: b"You aren't carrying it!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"say\0" as *const u8 as *const ::core::ffi::c_char,
                b"chant\0" as *const u8 as *const ::core::ffi::c_char,
                b"sing\0" as *const u8 as *const ::core::ffi::c_char,
                b"utter\0" as *const u8 as *const ::core::ffi::c_char,
                b"mumbl\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 5 as ::core::ffi::c_int,
        },
        message: b"NO_MESSAGE\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"unloc\0" as *const u8 as *const ::core::ffi::c_char,
                b"open\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I don't know how to lock or unlock such a thing.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"z\0" as *const u8 as *const ::core::ffi::c_char,
                b"nothi\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"NO_MESSAGE\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"close\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I don't know how to lock or unlock such a thing.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"light\0" as *const u8 as *const ::core::ffi::c_char,
                b"on\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I'm afraid I don't understand.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"extin\0" as *const u8 as *const ::core::ffi::c_char,
                b"off\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I'm afraid I don't understand.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"wave\0" as *const u8 as *const ::core::ffi::c_char,
                b"shake\0" as *const u8 as *const ::core::ffi::c_char,
                b"swing\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        message: b"Nothing happens.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"calm\0" as *const u8 as *const ::core::ffi::c_char,
                b"placa\0" as *const u8 as *const ::core::ffi::c_char,
                b"tame\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        message: b"I'm game.  Would you care to explain how?\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"walk\0" as *const u8 as *const ::core::ffi::c_char,
                b"run\0" as *const u8 as *const ::core::ffi::c_char,
                b"trave\0" as *const u8 as *const ::core::ffi::c_char,
                b"go\0" as *const u8 as *const ::core::ffi::c_char,
                b"proce\0" as *const u8 as *const ::core::ffi::c_char,
                b"conti\0" as *const u8 as *const ::core::ffi::c_char,
                b"explo\0" as *const u8 as *const ::core::ffi::c_char,
                b"follo\0" as *const u8 as *const ::core::ffi::c_char,
                b"turn\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 9 as ::core::ffi::c_int,
        },
        message: b"Where?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"attac\0" as *const u8 as *const ::core::ffi::c_char,
                b"kill\0" as *const u8 as *const ::core::ffi::c_char,
                b"fight\0" as *const u8 as *const ::core::ffi::c_char,
                b"hit\0" as *const u8 as *const ::core::ffi::c_char,
                b"strik\0" as *const u8 as *const ::core::ffi::c_char,
                b"slay\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 6 as ::core::ffi::c_int,
        },
        message: b"Don't be ridiculous!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"pour\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"You aren't carrying it!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"eat\0" as *const u8 as *const ::core::ffi::c_char,
                b"devou\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"Don't be ridiculous!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"drink\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"You have taken a drink from the stream.  The water tastes strongly of\nminerals, but is not unpleasant.  It is extremely cold.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"rub\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Rubbing the electric lamp is not particularly rewarding.  Anyway,\nnothing exciting happens.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"throw\0" as *const u8 as *const ::core::ffi::c_char,
                b"toss\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"You aren't carrying it!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"quit\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"find\0" as *const u8 as *const ::core::ffi::c_char,
                b"where\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I can only tell you what you see as you move about and manipulate\nthings.  I cannot tell you where remote things are.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"i\0" as *const u8 as *const ::core::ffi::c_char,
                b"inven\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I can only tell you what you see as you move about and manipulate\nthings.  I cannot tell you where remote things are.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"feed\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"There is nothing here to eat.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fill\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"You can't fill that.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"blast\0" as *const u8 as *const ::core::ffi::c_char,
                b"deton\0" as *const u8 as *const ::core::ffi::c_char,
                b"ignit\0" as *const u8 as *const ::core::ffi::c_char,
                b"blowu\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 4 as ::core::ffi::c_int,
        },
        message: b"Blasting requires dynamite.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"score\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fee\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fie\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"foe\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"foo\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fum\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"brief\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"On what?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"read\0" as *const u8 as *const ::core::ffi::c_char,
                b"perus\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I'm afraid I don't understand.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"break\0" as *const u8 as *const ::core::ffi::c_char,
                b"shatt\0" as *const u8 as *const ::core::ffi::c_char,
                b"smash\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        message: b"It is beyond your power to do that.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"wake\0" as *const u8 as *const ::core::ffi::c_char,
                b"distu\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"Don't be ridiculous!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"suspe\0" as *const u8 as *const ::core::ffi::c_char,
                b"pause\0" as *const u8 as *const ::core::ffi::c_char,
                b"save\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 3 as ::core::ffi::c_int,
        },
        message: b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"resum\0" as *const u8 as *const ::core::ffi::c_char,
                b"resta\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fly\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I'm game.  Would you care to explain how?\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"liste\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I'm afraid I don't understand.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"z'zzz\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Nothing happens.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"seed\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Seed set to %d\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"waste\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Game limit is now %d\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: ::core::ptr::null::<*const ::core::ffi::c_char>()
                as *mut *const ::core::ffi::c_char,
            n: 0 as ::core::ffi::c_int,
        },
        message: b"Huh?\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: false_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"thank\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"You're quite welcome.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"sesam\0" as *const u8 as *const ::core::ffi::c_char,
                b"opens\0" as *const u8 as *const ::core::ffi::c_char,
                b"abra\0" as *const u8 as *const ::core::ffi::c_char,
                b"abrac\0" as *const u8 as *const ::core::ffi::c_char,
                b"shaza\0" as *const u8 as *const ::core::ffi::c_char,
                b"hocus\0" as *const u8 as *const ::core::ffi::c_char,
                b"pocus\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 7 as ::core::ffi::c_int,
        },
        message: b"Good try, but that is an old worn-out magic word.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"help\0" as *const u8 as *const ::core::ffi::c_char,
                b"?\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"I know of places, actions, and things.  Most of my vocabulary\ndescribes places and is used to move you there.  To move, try words\nlike forest, building, downstream, enter, east, west, north, south,\nup, or down.  I know about a few special objects, like a black rod\nhidden in the cave.  These objects can be manipulated using some of\nthe action words that I know.  Usually you will need to give both the\nobject and action words (in either order), but sometimes I can infer\nthe object from the verb alone.  Some objects also imply verbs; in\nparticular, \"inventory\" implies \"take inventory\", which causes me to\ngive you a list of what you're carrying.  Some objects have unexpected\neffects; the effects are not always desirable!  Usually people having\ntrouble moving just need to try a few more words.  Usually people\ntrying unsuccessfully to manipulate an object are attempting something\nbeyond their (or my!) capabilities and should try a completely\ndifferent tack.  One point often confusing to beginners is that, when\nthere are several ways to go in a certain direction (e.g., if there\nare several holes in a wall), choosing that direction in effect\nchooses one of the ways at random; often, though, by specifying the\nplace you want to reach you can guarantee choosing the right path.\nAlso, to speed the game you can sometimes move long distances with a\nsingle word.  For example, \"building\" usually gets you to the building\nfrom anywhere above ground except when lost in the forest.  Also, note\nthat cave passages and forest paths turn a lot, so leaving one place\nheading north doesn't guarantee entering the next from the south.\nHowever (another important point), except when you've used a \"long\ndistance\" word such as \"building\", there is always a way to go back\nwhere you just came from unless I warn you to the contrary, even\nthough the direction that takes you back might not be the reverse of\nwhat got you here.  Good luck, and have fun!\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"no\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"OK\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"tree\0" as *const u8 as *const ::core::ffi::c_char,
                b"trees\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"The trees of the forest are large hardwood oak and maple, with an\noccasional grove of pine or spruce.  There is quite a bit of under-\ngrowth, largely birch and ash saplings plus nondescript bushes of\nvarious sorts.  This time of year visibility is quite restricted by\nall the leaves, but travel is quite easy if you detour around the\nspruce and berry bushes.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"dig\0" as *const u8 as *const ::core::ffi::c_char,
                b"excav\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"Digging without a shovel is quite impractical.  Even with a shovel\nprogress is unlikely.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"lost\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I'm as confused as you are.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"mist\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Mist is a white vapor, usually water, seen from time to time in\ncaverns.  It can be found anywhere but is frequently a sign of a deep\npit leading down to water.'\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"fuck\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Watch it!\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"stop\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know the word \"stop\".  Use \"quit\" if you want to give up.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [
                b"info\0" as *const u8 as *const ::core::ffi::c_char,
                b"infor\0" as *const u8 as *const ::core::ffi::c_char,
            ]
                .as_ptr() as *mut *const ::core::ffi::c_char,
            n: 2 as ::core::ffi::c_int,
        },
        message: b"For a summary of the most recent changes to the game, say \"news\".\nIf you want to end your adventure early, say \"quit\".  To suspend your\nadventure such that you can continue later, say \"suspend\" (or \"pause\"\nor \"save\").  To see how well you're doing, say \"score\".  To get full\ncredit for a treasure, you must have left it safely in the building,\nthough you get partial credit just for locating it.  You lose points\nfor getting killed, or for quitting, though the former costs you more.\nThere are also points based on how much (if any) of the cave you've\nmanaged to explore; in particular, there is a large bonus just for\ngetting in (to distinguish the beginners from the rest of the pack),\nand there are other ways to determine whether you've been through some\nof the more harrowing sections.  If you think you've found all the\ntreasures, just keep exploring for a while.  If nothing interesting\nhappens, you haven't found them all yet.  If something interesting\n*DOES* happen (incidentally, there *ARE* ways to hasten things along),\nit means you're getting a bonus and have an opportunity to garner many\nmore points in the Master's section.  I may occasionally offer hints\nif you seem to be having trouble.  If I do, I'll warn you in advance\nhow much it will affect your score to accept the hints.  Finally, to\nsave time, you may specify \"brief\", which tells me never to repeat the\nfull description of a place unless you explicitly ask me to.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"swim\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"I don't know how.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"wizar\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Wizards are not to be disturbed by such as you.\0" as *const u8
            as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"yes\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Guess again.\0" as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"news\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"Open Adventure is an author-approved open-source release of\nVersion 2.5 with, as yet, no gameplay changes.\nVersion 2.5 was essentially the same as Version II; the cave and the\nhazards therein are unchanged, and top score is still 430 points.\nThere are a few more hints, especially for some of the more obscure\npuzzles.  There are a few minor bugfixes and cosmetic changes.  You\ncan now save a game and resume it at once (formerly you had to wait a\nwhile first), but it now costs you a few points each time you save the\ngame.  Saved games are now stored in much smaller files than before.\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
    action_t {
        words: string_group_t {
            strs: [b"versi\0" as *const u8 as *const ::core::ffi::c_char].as_ptr()
                as *mut *const ::core::ffi::c_char,
            n: 1 as ::core::ffi::c_int,
        },
        message: b"There is a puff of orange smoke; within it, fiery runes spell out:\n\n\tOpen Adventure %V - http://www.catb.org/esr/open-adventure/\0"
            as *const u8 as *const ::core::ffi::c_char,
        noaction: true_0 != 0,
    },
];
#[no_mangle]
pub static mut tkey: [::core::ffi::c_long; 185] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_long,
    1 as ::core::ffi::c_int as ::core::ffi::c_long,
    16 as ::core::ffi::c_int as ::core::ffi::c_long,
    23 as ::core::ffi::c_int as ::core::ffi::c_long,
    30 as ::core::ffi::c_int as ::core::ffi::c_long,
    41 as ::core::ffi::c_int as ::core::ffi::c_long,
    49 as ::core::ffi::c_int as ::core::ffi::c_long,
    53 as ::core::ffi::c_int as ::core::ffi::c_long,
    68 as ::core::ffi::c_int as ::core::ffi::c_long,
    80 as ::core::ffi::c_int as ::core::ffi::c_long,
    89 as ::core::ffi::c_int as ::core::ffi::c_long,
    97 as ::core::ffi::c_int as ::core::ffi::c_long,
    110 as ::core::ffi::c_int as ::core::ffi::c_long,
    119 as ::core::ffi::c_int as ::core::ffi::c_long,
    127 as ::core::ffi::c_int as ::core::ffi::c_long,
    138 as ::core::ffi::c_int as ::core::ffi::c_long,
    154 as ::core::ffi::c_int as ::core::ffi::c_long,
    155 as ::core::ffi::c_int as ::core::ffi::c_long,
    164 as ::core::ffi::c_int as ::core::ffi::c_long,
    167 as ::core::ffi::c_int as ::core::ffi::c_long,
    180 as ::core::ffi::c_int as ::core::ffi::c_long,
    181 as ::core::ffi::c_int as ::core::ffi::c_long,
    182 as ::core::ffi::c_int as ::core::ffi::c_long,
    183 as ::core::ffi::c_int as ::core::ffi::c_long,
    190 as ::core::ffi::c_int as ::core::ffi::c_long,
    192 as ::core::ffi::c_int as ::core::ffi::c_long,
    196 as ::core::ffi::c_int as ::core::ffi::c_long,
    197 as ::core::ffi::c_int as ::core::ffi::c_long,
    206 as ::core::ffi::c_int as ::core::ffi::c_long,
    213 as ::core::ffi::c_int as ::core::ffi::c_long,
    216 as ::core::ffi::c_int as ::core::ffi::c_long,
    221 as ::core::ffi::c_int as ::core::ffi::c_long,
    223 as ::core::ffi::c_int as ::core::ffi::c_long,
    224 as ::core::ffi::c_int as ::core::ffi::c_long,
    232 as ::core::ffi::c_int as ::core::ffi::c_long,
    235 as ::core::ffi::c_int as ::core::ffi::c_long,
    238 as ::core::ffi::c_int as ::core::ffi::c_long,
    244 as ::core::ffi::c_int as ::core::ffi::c_long,
    249 as ::core::ffi::c_int as ::core::ffi::c_long,
    259 as ::core::ffi::c_int as ::core::ffi::c_long,
    265 as ::core::ffi::c_int as ::core::ffi::c_long,
    266 as ::core::ffi::c_int as ::core::ffi::c_long,
    274 as ::core::ffi::c_int as ::core::ffi::c_long,
    279 as ::core::ffi::c_int as ::core::ffi::c_long,
    282 as ::core::ffi::c_int as ::core::ffi::c_long,
    286 as ::core::ffi::c_int as ::core::ffi::c_long,
    292 as ::core::ffi::c_int as ::core::ffi::c_long,
    294 as ::core::ffi::c_int as ::core::ffi::c_long,
    296 as ::core::ffi::c_int as ::core::ffi::c_long,
    298 as ::core::ffi::c_int as ::core::ffi::c_long,
    300 as ::core::ffi::c_int as ::core::ffi::c_long,
    304 as ::core::ffi::c_int as ::core::ffi::c_long,
    308 as ::core::ffi::c_int as ::core::ffi::c_long,
    314 as ::core::ffi::c_int as ::core::ffi::c_long,
    317 as ::core::ffi::c_int as ::core::ffi::c_long,
    319 as ::core::ffi::c_int as ::core::ffi::c_long,
    323 as ::core::ffi::c_int as ::core::ffi::c_long,
    325 as ::core::ffi::c_int as ::core::ffi::c_long,
    331 as ::core::ffi::c_int as ::core::ffi::c_long,
    333 as ::core::ffi::c_int as ::core::ffi::c_long,
    334 as ::core::ffi::c_int as ::core::ffi::c_long,
    341 as ::core::ffi::c_int as ::core::ffi::c_long,
    344 as ::core::ffi::c_int as ::core::ffi::c_long,
    348 as ::core::ffi::c_int as ::core::ffi::c_long,
    350 as ::core::ffi::c_int as ::core::ffi::c_long,
    358 as ::core::ffi::c_int as ::core::ffi::c_long,
    370 as ::core::ffi::c_int as ::core::ffi::c_long,
    377 as ::core::ffi::c_int as ::core::ffi::c_long,
    382 as ::core::ffi::c_int as ::core::ffi::c_long,
    386 as ::core::ffi::c_int as ::core::ffi::c_long,
    392 as ::core::ffi::c_int as ::core::ffi::c_long,
    396 as ::core::ffi::c_int as ::core::ffi::c_long,
    399 as ::core::ffi::c_int as ::core::ffi::c_long,
    404 as ::core::ffi::c_int as ::core::ffi::c_long,
    407 as ::core::ffi::c_int as ::core::ffi::c_long,
    411 as ::core::ffi::c_int as ::core::ffi::c_long,
    413 as ::core::ffi::c_int as ::core::ffi::c_long,
    414 as ::core::ffi::c_int as ::core::ffi::c_long,
    418 as ::core::ffi::c_int as ::core::ffi::c_long,
    419 as ::core::ffi::c_int as ::core::ffi::c_long,
    420 as ::core::ffi::c_int as ::core::ffi::c_long,
    424 as ::core::ffi::c_int as ::core::ffi::c_long,
    426 as ::core::ffi::c_int as ::core::ffi::c_long,
    428 as ::core::ffi::c_int as ::core::ffi::c_long,
    431 as ::core::ffi::c_int as ::core::ffi::c_long,
    434 as ::core::ffi::c_int as ::core::ffi::c_long,
    436 as ::core::ffi::c_int as ::core::ffi::c_long,
    438 as ::core::ffi::c_int as ::core::ffi::c_long,
    440 as ::core::ffi::c_int as ::core::ffi::c_long,
    446 as ::core::ffi::c_int as ::core::ffi::c_long,
    447 as ::core::ffi::c_int as ::core::ffi::c_long,
    448 as ::core::ffi::c_int as ::core::ffi::c_long,
    453 as ::core::ffi::c_int as ::core::ffi::c_long,
    456 as ::core::ffi::c_int as ::core::ffi::c_long,
    459 as ::core::ffi::c_int as ::core::ffi::c_long,
    466 as ::core::ffi::c_int as ::core::ffi::c_long,
    470 as ::core::ffi::c_int as ::core::ffi::c_long,
    472 as ::core::ffi::c_int as ::core::ffi::c_long,
    478 as ::core::ffi::c_int as ::core::ffi::c_long,
    481 as ::core::ffi::c_int as ::core::ffi::c_long,
    486 as ::core::ffi::c_int as ::core::ffi::c_long,
    494 as ::core::ffi::c_int as ::core::ffi::c_long,
    497 as ::core::ffi::c_int as ::core::ffi::c_long,
    500 as ::core::ffi::c_int as ::core::ffi::c_long,
    506 as ::core::ffi::c_int as ::core::ffi::c_long,
    509 as ::core::ffi::c_int as ::core::ffi::c_long,
    512 as ::core::ffi::c_int as ::core::ffi::c_long,
    515 as ::core::ffi::c_int as ::core::ffi::c_long,
    525 as ::core::ffi::c_int as ::core::ffi::c_long,
    536 as ::core::ffi::c_int as ::core::ffi::c_long,
    539 as ::core::ffi::c_int as ::core::ffi::c_long,
    541 as ::core::ffi::c_int as ::core::ffi::c_long,
    547 as ::core::ffi::c_int as ::core::ffi::c_long,
    557 as ::core::ffi::c_int as ::core::ffi::c_long,
    563 as ::core::ffi::c_int as ::core::ffi::c_long,
    564 as ::core::ffi::c_int as ::core::ffi::c_long,
    565 as ::core::ffi::c_int as ::core::ffi::c_long,
    567 as ::core::ffi::c_int as ::core::ffi::c_long,
    576 as ::core::ffi::c_int as ::core::ffi::c_long,
    578 as ::core::ffi::c_int as ::core::ffi::c_long,
    582 as ::core::ffi::c_int as ::core::ffi::c_long,
    584 as ::core::ffi::c_int as ::core::ffi::c_long,
    588 as ::core::ffi::c_int as ::core::ffi::c_long,
    598 as ::core::ffi::c_int as ::core::ffi::c_long,
    603 as ::core::ffi::c_int as ::core::ffi::c_long,
    611 as ::core::ffi::c_int as ::core::ffi::c_long,
    617 as ::core::ffi::c_int as ::core::ffi::c_long,
    623 as ::core::ffi::c_int as ::core::ffi::c_long,
    628 as ::core::ffi::c_int as ::core::ffi::c_long,
    635 as ::core::ffi::c_int as ::core::ffi::c_long,
    643 as ::core::ffi::c_int as ::core::ffi::c_long,
    647 as ::core::ffi::c_int as ::core::ffi::c_long,
    657 as ::core::ffi::c_int as ::core::ffi::c_long,
    667 as ::core::ffi::c_int as ::core::ffi::c_long,
    677 as ::core::ffi::c_int as ::core::ffi::c_long,
    687 as ::core::ffi::c_int as ::core::ffi::c_long,
    697 as ::core::ffi::c_int as ::core::ffi::c_long,
    707 as ::core::ffi::c_int as ::core::ffi::c_long,
    717 as ::core::ffi::c_int as ::core::ffi::c_long,
    727 as ::core::ffi::c_int as ::core::ffi::c_long,
    737 as ::core::ffi::c_int as ::core::ffi::c_long,
    741 as ::core::ffi::c_int as ::core::ffi::c_long,
    743 as ::core::ffi::c_int as ::core::ffi::c_long,
    744 as ::core::ffi::c_int as ::core::ffi::c_long,
    747 as ::core::ffi::c_int as ::core::ffi::c_long,
    749 as ::core::ffi::c_int as ::core::ffi::c_long,
    753 as ::core::ffi::c_int as ::core::ffi::c_long,
    757 as ::core::ffi::c_int as ::core::ffi::c_long,
    761 as ::core::ffi::c_int as ::core::ffi::c_long,
    765 as ::core::ffi::c_int as ::core::ffi::c_long,
    769 as ::core::ffi::c_int as ::core::ffi::c_long,
    773 as ::core::ffi::c_int as ::core::ffi::c_long,
    777 as ::core::ffi::c_int as ::core::ffi::c_long,
    781 as ::core::ffi::c_int as ::core::ffi::c_long,
    785 as ::core::ffi::c_int as ::core::ffi::c_long,
    789 as ::core::ffi::c_int as ::core::ffi::c_long,
    793 as ::core::ffi::c_int as ::core::ffi::c_long,
    797 as ::core::ffi::c_int as ::core::ffi::c_long,
    801 as ::core::ffi::c_int as ::core::ffi::c_long,
    805 as ::core::ffi::c_int as ::core::ffi::c_long,
    809 as ::core::ffi::c_int as ::core::ffi::c_long,
    813 as ::core::ffi::c_int as ::core::ffi::c_long,
    817 as ::core::ffi::c_int as ::core::ffi::c_long,
    821 as ::core::ffi::c_int as ::core::ffi::c_long,
    825 as ::core::ffi::c_int as ::core::ffi::c_long,
    829 as ::core::ffi::c_int as ::core::ffi::c_long,
    833 as ::core::ffi::c_int as ::core::ffi::c_long,
    837 as ::core::ffi::c_int as ::core::ffi::c_long,
    838 as ::core::ffi::c_int as ::core::ffi::c_long,
    840 as ::core::ffi::c_int as ::core::ffi::c_long,
    847 as ::core::ffi::c_int as ::core::ffi::c_long,
    851 as ::core::ffi::c_int as ::core::ffi::c_long,
    855 as ::core::ffi::c_int as ::core::ffi::c_long,
    859 as ::core::ffi::c_int as ::core::ffi::c_long,
    862 as ::core::ffi::c_int as ::core::ffi::c_long,
    863 as ::core::ffi::c_int as ::core::ffi::c_long,
    864 as ::core::ffi::c_int as ::core::ffi::c_long,
    868 as ::core::ffi::c_int as ::core::ffi::c_long,
    871 as ::core::ffi::c_int as ::core::ffi::c_long,
    872 as ::core::ffi::c_int as ::core::ffi::c_long,
    873 as ::core::ffi::c_int as ::core::ffi::c_long,
    874 as ::core::ffi::c_int as ::core::ffi::c_long,
    875 as ::core::ffi::c_int as ::core::ffi::c_long,
    876 as ::core::ffi::c_int as ::core::ffi::c_long,
    877 as ::core::ffi::c_int as ::core::ffi::c_long,
];
#[no_mangle]
pub static mut travel: [travelop_t; 878] = [
    travelop_t {
        motion: 0 as ::core::ffi::c_long,
        condtype: 0 as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: 0 as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_2 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_5 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_13 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: STREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROADEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST20 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: WHICH_WAY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_32 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: XYZZY as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLUGH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_5 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SEWER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: STREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SEWER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_4 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_5 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: STREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: UPSTREAM_DOWNSTREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_2 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST15 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST21 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST17 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST17 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST19 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOMAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_4 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_5 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_16 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_60 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: STREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_6 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_12 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_4 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_13 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: GRATE_NOWAY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: GRATE_NOWAY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_18 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_51 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_20 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_22 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_51 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTRANCE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_18 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_24 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COBBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_25 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: XYZZY as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTRANCE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_51 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTRANCE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_51 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_25 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_AWKWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DEPRESSION as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 3 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTRANCE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BELOWGRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_51 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_34 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_33 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CRACK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CRACK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: LEFT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_10 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_34 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_35 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: NUGGET as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_55 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_JUMBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: CROSS_BRIDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOMAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_10 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FLOORHOLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: RIGHT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FLOORHOLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SOUTHSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: LEFT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SOUTHSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 11 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SNAKEBLOCK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 35 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: SNAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SNAKEBLOCK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_66 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOWHERE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOWHERE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLAB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_61 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLAB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_52 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TOO_FAR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 24 as ::core::ffi::c_long,
        condarg2: 2.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIMBSTALK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NARROW as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: CROSS_BRIDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOMAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 12 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NO_CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PARALLEL1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_55 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_52 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 24 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOCLIMB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLANTTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: PLUGH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FLOORHOLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_JUMBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_53 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_JUMBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_54 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_JUMBLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WINDOW1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: EMERALD as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_55 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_55 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FLOORHOLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_52 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FLOORHOLE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DUSTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SMALLPITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_60 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: STREAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_4 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_5 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: DONT_FIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BROKEN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_52 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_58 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PARALLEL2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGEAST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGEAST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BIRD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTBANK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_52 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGEAST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 100 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: true_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGEAST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CROSSOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DUSTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DUSTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_59 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DUSTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ANTEROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 65 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_61 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLAB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 60 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 70 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DUSTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 50 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 75 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_THREEJUNCTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 65 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ANTEROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 80 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_25 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SOFTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 50 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_31 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_EASTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLAB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_61 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLAB as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 31 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MIRRORCANYON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_THREEJUNCTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TOPSTALACTITE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WINDOW2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WINDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADCRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_KINGHALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 31 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WIDEPLACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TIGHTPLACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WIDEPLACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WIDEPLACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BOULDERS1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PITBRINK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_27 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTPIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WESTEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CAVERN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NARROW as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CAVEIN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_IMMENSE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_27 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_27 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 9 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 9 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CAVERN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 9 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WATERFALL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: RUSTY_DOOR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_IMMENSE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_IMMENSE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_27 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GIANTROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_INCLINE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWISSCHEESE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CAVERN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ORIENTAL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALCOVE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CAVERN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MISTY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALCOVE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: EMERALD as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOF6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DARKROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_22 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DARKROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ARCHED as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_38 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ARCHED as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLOPING1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: CLAM as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: CLAM_BLOCKER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: OYSTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: OYSTER_BLOCKER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CULDESAC as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLOPING1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLOPING1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SHELLROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_COMPLEX as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BEDQUILT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WITTSEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LONGWEST as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 95 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: FUTILE_CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ANTEROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: WAY_BLOCKED as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_THREEJUNCTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECKBROKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 40 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 40 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 40 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_pct as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 50 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MIRRORCANYON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_MIRRORCANYON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESBOTTOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ALIKE13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SW as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: GRATE_NOWAY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WINDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 32 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BRIDGE_GONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 32 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOMAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: CROSS_BRIDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LOWROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SWCHASM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NASTY_DRAGON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NASTY_DRAGON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SECRET3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NASTY_DRAGON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: FORWARD as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: NASTY_DRAGON as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CORRIDOR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: TROLL as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: TROLL_BLOCKS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_41 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_special,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: CROSS_BRIDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_40 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NECHASM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_40 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CORRIDOR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: LEFT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LIMESTONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: RIGHT as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LIMESTONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LIMESTONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_40 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BOULDERS2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BOULDERS2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_23 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: RIDICULOUS_ATTEMPT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRUESOME as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_WARMWALLS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_40 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LIMESTONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LIMESTONE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: INSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_40 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: ENTER as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BARRENFRONT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_15 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FORK as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_28 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BREATHTAKING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DIFFERENT2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 38 as ::core::ffi::c_long,
        condarg2: 0.0f64 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROUGHHEWN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BADDIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LARGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEADEND13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROUGHHEWN as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_with as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: OGRE as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: OGRE_SNARL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_STOREROOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LARGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_LARGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_START as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST19 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST18 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST3 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST4 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST5 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST6 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST22 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST7 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_SLIT as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_GRATE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST10 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST22 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST9 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST22 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_VALLEY as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST1 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST20 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROADEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST16 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST15 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST16 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST22 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROADEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST17 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST17 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST14 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST15 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST18 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST16 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST16 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFF as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST19 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST17 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST21 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST18 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFF as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST20 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_HILL as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST21 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST19 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST13 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST20 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_ROADEND as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST18 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST21 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: EAST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST8 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: WEST as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST11 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST15 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOREST12 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_39 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOMAKE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: NORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESNORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESERVOIR as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_42 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CROSS as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_not as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 45 as ::core::ffi::c_long,
        condarg2: 1.0f64 as ::core::ffi::c_long,
        desttype: dest_speak,
        destval: BAD_DIRECTION as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SOUTH as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESBOTTOM as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TREACHEROUS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TREACHEROUS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TREACHEROUS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_STEEP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_STEEP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESNORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_RESNORTH as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TREACHEROUS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_TREACHEROUS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFBASE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFBASE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_STEEP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: SE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_STEEP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFBASE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_carry as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: OBJ_46 as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFTOP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: UP as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_FOOTSLIP as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOWHERE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFLEDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: MOT_56 as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: DOWN as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFACE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: NE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_REACHDEAD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_REACHDEAD as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: SW as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFLEDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: OUTSIDE as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFLEDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: false_0 != 0,
    },
    travelop_t {
        motion: CRAWL as ::core::ffi::c_int as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_CLIFFLEDGE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_NOWHERE as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_DEBRIS as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_BUILDING as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_PLOVER as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
    travelop_t {
        motion: 1 as ::core::ffi::c_long,
        condtype: cond_goto as ::core::ffi::c_int as ::core::ffi::c_long,
        condarg1: 0 as ::core::ffi::c_long,
        condarg2: 0 as ::core::ffi::c_long,
        desttype: dest_goto,
        destval: LOC_Y2 as ::core::ffi::c_int as ::core::ffi::c_long,
        nodwarves: false_0 != 0,
        stop: true_0 != 0,
    },
];
#[no_mangle]
pub static mut ignore: *const ::core::ffi::c_char =
    b"LXGZI\0" as *const u8 as *const ::core::ffi::c_char;
