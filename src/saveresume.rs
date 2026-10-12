use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn readline(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn time(__timer: *mut time_t) -> time_t;
    static objects: [object_t; 0];
    static mut arbitrary_messages: [*const ::core::ffi::c_char; 0];
    static mut game: game_t;
    fn rspeak(_: vocab_t, ...);
    fn yes(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> bool;
}
pub type size_t = usize;
pub type __int32_t = i32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    #[bitfield(name = "_flags2", ty = "::core::ffi::c_int", bits = "0..=23")]
    pub _flags2: [u8; 3],
    pub _short_backupbuf: [::core::ffi::c_char; 1],
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: ::core::ffi::c_int,
    pub _unused3: ::core::ffi::c_int,
    pub _total_written: __uint64_t,
    pub _unused2: [::core::ffi::c_char; 8],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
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
pub type scorebonus = ::core::ffi::c_uint;
pub const victory: scorebonus = 3;
pub const defeat: scorebonus = 2;
pub const splatter: scorebonus = 1;
pub const none: scorebonus = 0;
pub type score_t = scorebonus;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const GO_DWARFWAKE: C2RustUnnamed = 7;
pub const GO_UNKNOWN: C2RustUnnamed = 6;
pub const GO_WORD2: C2RustUnnamed = 5;
pub const GO_CHECKHINT: C2RustUnnamed = 4;
pub const GO_CLEAROBJ: C2RustUnnamed = 3;
pub const GO_TOP: C2RustUnnamed = 2;
pub const GO_MOVE: C2RustUnnamed = 1;
pub const GO_TERMINATE: C2RustUnnamed = 0;
pub type vocab_t = ::core::ffi::c_int;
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
pub struct save_t {
    pub savetime: int64_t,
    pub mode: int32_t,
    pub version: int32_t,
    pub game: game_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXIT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NLOCATIONS: ::core::ffi::c_int = 184 as ::core::ffi::c_int;
pub const NOBJECTS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const NDEATHS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const CONTENTED_BEAR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BEAR_DEAD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LCG_M: ::core::ffi::c_long = 1048576 as ::core::ffi::c_long;
pub const NDWARVES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const READ_MODE: [::core::ffi::c_char; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"rb\0") };
pub const WRITE_MODE: [::core::ffi::c_char; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"wb\0") };
pub const STATE_NOTFOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const VRSION: ::core::ffi::c_int = 29 as ::core::ffi::c_int;
#[no_mangle]
pub static mut save: save_t = save_t {
    savetime: 0,
    mode: 0,
    version: 0,
    game: game_t {
        lcg_x: 0,
        abbnum: 0,
        bonus: none,
        chloc: 0,
        chloc2: 0,
        clock1: 0,
        clock2: 0,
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
        foobar: 0,
        holdng: 0,
        igo: 0,
        iwest: 0,
        knfloc: 0,
        limit: 0,
        loc: 0,
        newloc: 0,
        numdie: 0,
        oldloc: 0,
        oldlc2: 0,
        oldobj: 0,
        saved: 0,
        tally: 0,
        thresh: 0,
        trndex: 0,
        trnluz: 0,
        turns: 0,
        zzword: [0; 6],
        abbrev: [0; 185],
        atloc: [0; 185],
        dseen: [0; 7],
        dloc: [0; 7],
        odloc: [0; 7],
        fixed: [0; 70],
        link: [0; 139],
        place: [0; 70],
        hinted: [0; 10],
        hintlc: [0; 10],
        prop: [0; 70],
    },
};
#[no_mangle]
pub unsafe extern "C" fn savefile(mut fp: *mut FILE, mut version: int32_t) -> ::core::ffi::c_int {
    save.savetime = time(::core::ptr::null_mut::<time_t>()) as int64_t;
    save.mode = -(1 as ::core::ffi::c_int) as int32_t;
    save.version = if version == 0 as int32_t {
        VRSION as int32_t
    } else {
        version
    };
    save.game = game;
    fwrite(
        &raw mut save as *const ::core::ffi::c_void,
        ::core::mem::size_of::<save_t>() as size_t,
        1 as size_t,
        fp,
    ) != 0;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn suspend() -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    rspeak(SUSPEND_WARNING as ::core::ffi::c_int as vocab_t);
    if !yes(
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(THIS_ACCEPTABLE as ::core::ffi::c_int as isize),
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(OK_MAN as ::core::ffi::c_int as isize),
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(OK_MAN as ::core::ffi::c_int as isize),
    ) {
        return GO_CLEAROBJ as ::core::ffi::c_int;
    }
    game.saved = game.saved + 5 as ::core::ffi::c_int;
    while fp.is_null() {
        let mut name: *mut ::core::ffi::c_char =
            readline(b"\nFile name: \0" as *const u8 as *const ::core::ffi::c_char);
        if name.is_null() {
            return GO_TOP as ::core::ffi::c_int;
        }
        fp = fopen(name, WRITE_MODE.as_ptr()) as *mut FILE;
        if fp.is_null() {
            printf(
                b"Can't open file %s, try again.\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
            );
        }
        free(name as *mut ::core::ffi::c_void);
    }
    savefile(fp, VRSION as int32_t);
    fclose(fp);
    rspeak(RESUME_HELP as ::core::ffi::c_int as vocab_t);
    exit(EXIT_SUCCESS);
}
#[no_mangle]
pub unsafe extern "C" fn resume() -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if game.loc != 1 as ::core::ffi::c_int
        || game.abbrev[1 as ::core::ffi::c_int as usize] != 1 as ::core::ffi::c_int
    {
        rspeak(RESUME_ABANDON as ::core::ffi::c_int as vocab_t);
        if !yes(
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(THIS_ACCEPTABLE as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(OK_MAN as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(OK_MAN as ::core::ffi::c_int as isize),
        ) {
            return GO_CLEAROBJ as ::core::ffi::c_int;
        }
    }
    while fp.is_null() {
        let mut name: *mut ::core::ffi::c_char =
            readline(b"\nFile name: \0" as *const u8 as *const ::core::ffi::c_char);
        if name.is_null() {
            return GO_TOP as ::core::ffi::c_int;
        }
        fp = fopen(name, READ_MODE.as_ptr()) as *mut FILE;
        if fp.is_null() {
            printf(
                b"Can't open file %s, try again.\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
            );
        }
        free(name as *mut ::core::ffi::c_void);
    }
    return restore(fp);
}
#[no_mangle]
pub unsafe extern "C" fn restore(mut fp: *mut FILE) -> ::core::ffi::c_int {
    fread(
        &raw mut save as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<save_t>() as size_t,
        1 as size_t,
        fp,
    ) != 0;
    fclose(fp);
    if save.version != VRSION as int32_t {
        rspeak(
            VERSION_SKEW as ::core::ffi::c_int as vocab_t,
            save.version / 10 as int32_t,
            save.version % 10 as int32_t,
            VRSION / 10 as ::core::ffi::c_int,
            29 as ::core::ffi::c_int % 10 as ::core::ffi::c_int,
        );
    } else if is_valid(save.game) {
        game = save.game;
    }
    return GO_TOP as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn is_valid(mut valgame: game_t) -> bool {
    if valgame.abbnum == 0 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if valgame.lcg_x as ::core::ffi::c_long >= LCG_M {
        valgame.lcg_x = (valgame.lcg_x as ::core::ffi::c_long % LCG_M) as int32_t;
    }
    if (valgame.lcg_x as ::core::ffi::c_long) < LCG_M {
        valgame.lcg_x = (LCG_M + valgame.lcg_x as ::core::ffi::c_long % LCG_M) as int32_t;
    }
    if valgame.chloc < -(1 as ::core::ffi::c_int)
        || valgame.chloc > NLOCATIONS
        || valgame.chloc2 < -(1 as ::core::ffi::c_int)
        || valgame.chloc2 > NLOCATIONS
        || valgame.loc < 0 as ::core::ffi::c_int
        || valgame.loc > NLOCATIONS
        || valgame.newloc < 0 as ::core::ffi::c_int
        || valgame.newloc > NLOCATIONS
        || valgame.oldloc < 0 as ::core::ffi::c_int
        || valgame.oldloc > NLOCATIONS
        || valgame.oldlc2 < 0 as ::core::ffi::c_int
        || valgame.oldlc2 > NLOCATIONS
    {
        return false_0 != 0;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i <= NDWARVES {
        if valgame.dloc[i as usize] < -(1 as ::core::ffi::c_int)
            || valgame.dloc[i as usize] > NLOCATIONS
            || valgame.odloc[i as usize] < -(1 as ::core::ffi::c_int)
            || valgame.odloc[i as usize] > NLOCATIONS
        {
            return false_0 != 0;
        }
        i += 1;
    }
    let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i_0 <= NOBJECTS {
        if valgame.place[i_0 as usize] < -(1 as ::core::ffi::c_int)
            || valgame.place[i_0 as usize] > NLOCATIONS
            || valgame.fixed[i_0 as usize] < -(1 as ::core::ffi::c_int)
            || valgame.fixed[i_0 as usize] > NLOCATIONS
        {
            return false_0 != 0;
        }
        i_0 += 1;
    }
    if valgame.dtotal < 0 as ::core::ffi::c_int
        || valgame.dtotal > NDWARVES
        || valgame.dkill < 0 as ::core::ffi::c_int
        || valgame.dkill > NDWARVES
    {
        return false_0 != 0;
    }
    if valgame.numdie >= NDEATHS {
        return false_0 != 0;
    }
    let mut temp_tally: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut treasure: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while treasure <= NOBJECTS {
        if (*(&raw const objects as *const object_t).offset(treasure as isize)).is_treasure {
            if valgame.prop[treasure as usize] == STATE_NOTFOUND {
                temp_tally += 1;
            }
        }
        treasure += 1;
    }
    if temp_tally != valgame.tally {
        return false_0 != 0;
    }
    let mut current_block_38: u64;
    let mut obj: obj_t = 0 as obj_t;
    while obj <= NOBJECTS {
        if valgame.prop[obj as usize] < STATE_NOTFOUND
            || valgame.prop[obj as usize] > 1 as ::core::ffi::c_int
        {
            match obj {
                62 | 31 | 8 | 20 | 24 | 25 | 33 | 42 | 56 | 58 | 64 => {
                    if valgame.prop[obj as usize] == 2 as ::core::ffi::c_int {
                        current_block_38 = 3275366147856559585;
                    } else {
                        current_block_38 = 14156331183014003305;
                    }
                }
                35 => {
                    current_block_38 = 14156331183014003305;
                }
                _ => {
                    current_block_38 = 6069858220704345353;
                }
            }
            match current_block_38 {
                3275366147856559585 => {}
                _ => {
                    match current_block_38 {
                        14156331183014003305 => {
                            if valgame.prop[BEAR as ::core::ffi::c_int as usize] == CONTENTED_BEAR
                                || valgame.prop[BEAR as ::core::ffi::c_int as usize] == BEAR_DEAD
                            {
                                current_block_38 = 3275366147856559585;
                            } else {
                                current_block_38 = 6069858220704345353;
                            }
                        }
                        _ => {}
                    }
                    match current_block_38 {
                        3275366147856559585 => {}
                        _ => return false_0 != 0,
                    }
                }
            }
        }
        obj += 1;
    }
    let mut loc: loc_t = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
    while loc <= NLOCATIONS {
        if valgame.atloc[loc as usize] < NO_OBJECT as ::core::ffi::c_int
            || valgame.atloc[loc as usize] > NOBJECTS * 2 as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        loc += 1;
    }
    let mut obj_0: obj_t = 0 as obj_t;
    while obj_0 <= NOBJECTS * 2 as ::core::ffi::c_int {
        if valgame.link[obj_0 as usize] < NO_OBJECT as ::core::ffi::c_int
            || valgame.link[obj_0 as usize] > NOBJECTS * 2 as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        obj_0 += 1;
    }
    return true_0 != 0;
}
