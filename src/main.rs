#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
#[macro_use]
extern crate c2rust_bitfields;
#[allow(unused_imports)]
use ::advent_rs;
pub use advent_rs::src::advent::Game as game_t;
pub use advent_rs::src::advent::Settings as settings_t;
use advent_rs::src::globals::{game, settings};
use advent_rs::src::misc::{drop as drop_0, randrange};
use advent_rs::src::init::initialise;
use advent_rs::src::score::{terminate};
use advent_rs::src::advent::{ScoreBonus, Termination};
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stderr: *mut FILE;
    static mut stdout: *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    static mut optarg: *mut ::core::ffi::c_char;
    fn getopt(
        ___argc: ::core::ffi::c_int,
        ___argv: *const *mut ::core::ffi::c_char,
        __shortopts: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn signal(__sig: ::core::ffi::c_int, __handler: __sighandler_t) -> __sighandler_t;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    static locations: [location_t; 0];
    static objects: [object_t; 0];
    static mut arbitrary_messages: [*const ::core::ffi::c_char; 0];
    static turn_thresholds: [turn_threshold_t; 0];
    static obituaries: [obituary_t; 0];
    static hints: [hint_t; 0];
    static mut conditions: [::core::ffi::c_long; 0];
    static travel: [travelop_t; 0];
    static tkey: [::core::ffi::c_long; 0];
    fn get_command_input(_: *mut command_t) -> bool;
    fn clear_command(_: *mut command_t);
    fn speak(_: *const ::core::ffi::c_char, ...);
    fn sspeak(msg: ::core::ffi::c_int, ...);
    fn pspeak(_: vocab_t, _: speaktype, _: bool, _: ::core::ffi::c_int, ...);
    fn rspeak(_: vocab_t, ...);
    fn yes(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> bool;
    fn juggle(_: obj_t);
    #[link_name = "move"]
    fn move_0(_: obj_t, _: loc_t);
    fn put(_: obj_t, _: ::core::ffi::c_int, _: ::core::ffi::c_int) -> loc_t;
    fn carry(_: obj_t, _: loc_t);
    fn atdwrf(_: loc_t) -> ::core::ffi::c_int;
    fn tstbit(_: ::core::ffi::c_int, _: ::core::ffi::c_int) -> bool;
    fn restore(_: *mut FILE) -> ::core::ffi::c_int;
    fn action(_: command_t) -> phase_codes_t;
    fn state_change(_: obj_t, _: ::core::ffi::c_int);
    fn bug(_: bugtype, _: *const ::core::ffi::c_char) -> !;
}
pub type size_t = usize;
pub type __int32_t = i32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int32_t = __int32_t;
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
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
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
pub struct hint_t {
    pub number: ::core::ffi::c_int,
    pub turns: ::core::ffi::c_int,
    pub penalty: ::core::ffi::c_int,
    pub question: *const ::core::ffi::c_char,
    pub hint: *const ::core::ffi::c_char,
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
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIGINT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const NOBJECTS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const NHINTS: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const NDEATHS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const NTHRESHOLDS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LAMP_DARK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LAMP_BRIGHT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GRATE_CLOSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STEPS_DOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STEPS_UP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BIRD_CAGED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SNAKE_CHASED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const UNBRIDGED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EMPTY_BOTTLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PLANT_THIRSTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const AXE_HERE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BRIDGE_WRECKED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TROLL_UNPAID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TROLL_PAIDONCE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TROLL_GONE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BEAR_DEAD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const FRESH_BATTERIES: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DEAD_BATTERIES: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ENDGAME_SIGN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RUG_DRAGON: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CHAIN_HEAP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CHAINING_BEAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LINESIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const NDWARVES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PIRATE: ::core::ffi::c_int = NDWARVES;
pub const NOVICELIMIT: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
pub const WARNTIME: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const PANICTIME: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const BATTERYLIFE: ::core::ffi::c_int = 2500 as ::core::ffi::c_int;
pub const WORD_NOT_FOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const WORD_EMPTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CARRIED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STATE_NOTFOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STATE_FOUND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_FIXED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_FREE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut empty_command_word: command_word_t = unsafe {
    command_word_t {
        raw: ::core::mem::transmute::<
            [u8; 1024],
            [::core::ffi::c_char; 1024],
        >(
            *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        id: WORD_EMPTY,
        type_0: NO_WORD_TYPE,
    }
};
unsafe extern "C" fn sig_handler(mut signo: ::core::ffi::c_int) {
    // The log file is unbuffered, so there is nothing to flush.
    let _ = signo;
    exit(EXIT_FAILURE);
}
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ch: ::core::ffi::c_int = 0;
    let mut opts: *const ::core::ffi::c_char =
        b"l:or:\0" as *const u8 as *const ::core::ffi::c_char;
    let mut usage: *const ::core::ffi::c_char =
        b"Usage: %s [-l logfilename] [-o] [-r restorefilename]\n\0" as *const u8
            as *const ::core::ffi::c_char;
    let mut rfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    // TRANSITIONAL: converted modules print through Rust's stdout while the
    // rest still use libc's; make libc's unbuffered so the two interleave
    // in order.
    setvbuf(stdout, ::core::ptr::null_mut(), 2, 0);
    loop {
        ch = getopt(argc, argv as *const *mut ::core::ffi::c_char, opts);
        if !(ch != EOF) {
            break;
        }
        match ch {
            108 => {
                let name = ::std::ffi::CStr::from_ptr(optarg).to_string_lossy().into_owned();
                settings.logfp = ::std::fs::File::create(name).ok();
                if settings.logfp.is_none() {
                    fprintf(
                        stderr,
                        b"advent: can't open logfile %s for write\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        optarg,
                    );
                }
                signal(
                    SIGINT,
                    Some(sig_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
                );
            }
            111 => {
                settings.oldstyle = true_0 != 0;
                settings.prompt = false_0 != 0;
            }
            114 => {
                rfp = fopen(optarg, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
                if rfp.is_null() {
                    fprintf(
                        stderr,
                        b"advent: can't open save file %s for read\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        optarg,
                    );
                }
            }
            _ => {
                fprintf(
                    stderr,
                    usage,
                    *argv.offset(0 as ::core::ffi::c_int as isize),
                );
                fprintf(
                    stderr,
                    b"        -l create a log file of your game named as specified'\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    stderr,
                    b"        -o 'oldstyle' (no prompt, no command editing, displays 'Initialising...')\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    stderr,
                    b"        -r restore from specified saved game file\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                exit(EXIT_FAILURE);
            }
        }
    }
    // TRANSITIONAL: this module still reads the raw conditions table, so mark
    // the forced-move locations in it the way C's initialise() did.
    let mut i_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i_0 <= advent_rs::src::dungeon_bridge::NLOCATIONS {
        if !((*(&raw const locations as *const location_t).offset(i_0 as isize))
            .description
            .big
            .is_null()
            || *(&raw const tkey as *const ::core::ffi::c_long).offset(i_0 as isize)
                == 0 as ::core::ffi::c_long)
        {
            let mut k: ::core::ffi::c_int = *(&raw const tkey as *const ::core::ffi::c_long)
                .offset(i_0 as isize)
                as ::core::ffi::c_int;
            if (*(&raw const travel as *const travelop_t).offset(k as isize)).motion
                == 1 as ::core::ffi::c_long
            {
                // COND_FORCED is bit 8.
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(i_0 as isize) |=
                    ((1 as ::core::ffi::c_int) << 8) as ::core::ffi::c_long;
            }
        }
        i_0 += 1;
    }
    let mut seedval: ::core::ffi::c_int = initialise(&mut game, &settings);
    if rfp.is_null() {
        game.novice = yes(
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(WELCOME_YOU as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(CAVE_NEARBY as ::core::ffi::c_int as isize),
            *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                .offset(NO_MESSAGE as ::core::ffi::c_int as isize),
        );
        if game.novice {
            game.limit = NOVICELIMIT as turn_t;
        }
    } else {
        restore(rfp);
    }
    if let Some(logfp) = settings.logfp.as_mut() {
        use std::io::Write;
        let _ = writeln!(logfp, "seed {}", seedval);
    }
    loop {
        if !do_move() {
            continue;
        }
        if !do_command() {
            break;
        }
    }
    terminate(&game, Termination::QuitGame);
}
unsafe extern "C" fn checkhints() {
    if *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
        >= game.conds as ::core::ffi::c_long
    {
        let mut hint: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while hint < NHINTS {
            if !(game.hinted[hint as usize] != 0) {
                if !tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    hint + 1 as ::core::ffi::c_int + 10 as ::core::ffi::c_int,
                ) {
                    game.hintlc[hint as usize] = -(1 as ::core::ffi::c_int);
                }
                game.hintlc[hint as usize] += 1;
                if game.hintlc[hint as usize]
                    >= (*(&raw const hints as *const hint_t).offset(hint as isize)).turns
                {
                    let mut i: ::core::ffi::c_int = 0;
                    match hint {
                        0 => {
                            if !(game.prop[GRATE as ::core::ffi::c_int as usize] == GRATE_CLOSED
                                && !(game.place[KEYS as ::core::ffi::c_int as usize] == game.loc
                                    || game.fixed[KEYS as ::core::ffi::c_int as usize] == game.loc
                                    || game.place[KEYS as ::core::ffi::c_int as usize] == CARRIED))
                            {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        1 => {
                            if !(game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
                                && game.place[ROD as ::core::ffi::c_int as usize] == CARRIED
                                && game.oldobj == BIRD as ::core::ffi::c_int)
                            {
                                return;
                            }
                        }
                        2 => {
                            if !((game.place[SNAKE as ::core::ffi::c_int as usize] == game.loc
                                || game.fixed[SNAKE as ::core::ffi::c_int as usize] == game.loc
                                || game.place[SNAKE as ::core::ffi::c_int as usize] == CARRIED)
                                && !(game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
                                    || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
                                    || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED))
                            {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        3 => {
                            if !(game.atloc[game.loc as usize] == NO_OBJECT as ::core::ffi::c_int
                                && game.atloc[game.oldloc as usize]
                                    == NO_OBJECT as ::core::ffi::c_int
                                && game.atloc[game.oldlc2 as usize]
                                    == NO_OBJECT as ::core::ffi::c_int
                                && game.holdng > 1 as ::core::ffi::c_int)
                            {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        4 => {
                            if !(game.prop[EMERALD as ::core::ffi::c_int as usize]
                                != STATE_NOTFOUND
                                && game.prop[PYRAMID as ::core::ffi::c_int as usize]
                                    == STATE_NOTFOUND)
                            {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        5 => {}
                        6 => {
                            if !(game.dflag == 0 as ::core::ffi::c_int) {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        7 => {
                            if !(game.atloc[game.loc as usize] == NO_OBJECT as ::core::ffi::c_int
                                && game.atloc[game.oldloc as usize]
                                    == NO_OBJECT as ::core::ffi::c_int
                                && game.atloc[game.oldlc2 as usize]
                                    == NO_OBJECT as ::core::ffi::c_int)
                            {
                                return;
                            }
                        }
                        8 => {
                            i = atdwrf(game.loc);
                            if i < 0 as ::core::ffi::c_int {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                            if !((game.place[OGRE as ::core::ffi::c_int as usize] == game.loc
                                || game.fixed[OGRE as ::core::ffi::c_int as usize] == game.loc
                                || game.place[OGRE as ::core::ffi::c_int as usize] == CARRIED)
                                && i == 0 as ::core::ffi::c_int)
                            {
                                return;
                            }
                        }
                        9 => {
                            if !(game.tally == 1 as ::core::ffi::c_int
                                && game.prop[JADE as ::core::ffi::c_int as usize]
                                    < 0 as ::core::ffi::c_int)
                            {
                                game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                                return;
                            }
                        }
                        _ => {
                            bug(
                                HINT_NUMBER_EXCEEDS_GOTO_LIST,
                                b"HINT_NUMBER_EXCEEDS_GOTO_LIST\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    game.hintlc[hint as usize] = 0 as ::core::ffi::c_int;
                    if !yes(
                        (*(&raw const hints as *const hint_t).offset(hint as isize)).question,
                        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                            .offset(NO_MESSAGE as ::core::ffi::c_int as isize),
                        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                            .offset(OK_MAN as ::core::ffi::c_int as isize),
                    ) {
                        return;
                    }
                    rspeak(
                        HINT_COST as ::core::ffi::c_int as vocab_t,
                        (*(&raw const hints as *const hint_t).offset(hint as isize)).penalty,
                        (*(&raw const hints as *const hint_t).offset(hint as isize)).penalty,
                    );
                    game.hinted[hint as usize] = yes(
                        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                            .offset(WANT_HINT as ::core::ffi::c_int as isize),
                        (*(&raw const hints as *const hint_t).offset(hint as isize)).hint,
                        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
                            .offset(OK_MAN as ::core::ffi::c_int as isize),
                    ) as ::core::ffi::c_int;
                    if game.hinted[hint as usize] != 0 && game.limit > WARNTIME {
                        game.limit += WARNTIME
                            * (*(&raw const hints as *const hint_t).offset(hint as isize)).penalty;
                    }
                }
            }
            hint += 1;
        }
    }
}
unsafe extern "C" fn spotted_by_pirate(mut i: ::core::ffi::c_int) -> bool {
    if i != PIRATE {
        return false_0 != 0;
    }
    if game.loc == game.chloc || game.prop[CHEST as ::core::ffi::c_int as usize] != STATE_NOTFOUND {
        return true_0 != 0;
    }
    let mut snarfed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut movechest: bool = false_0 != 0;
    let mut robplayer: bool = false_0 != 0;
    let mut treasure: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while treasure <= NOBJECTS {
        if (*(&raw const objects as *const object_t).offset(treasure as isize)).is_treasure {
            if !(treasure == PYRAMID as ::core::ffi::c_int
                && (game.loc
                    == (*(&raw const objects as *const object_t)
                        .offset(PYRAMID as ::core::ffi::c_int as isize))
                    .plac
                    || game.loc
                        == (*(&raw const objects as *const object_t)
                            .offset(EMERALD as ::core::ffi::c_int as isize))
                        .plac))
            {
                if game.place[treasure as usize] == CARRIED
                    || (game.place[treasure as usize] == game.loc
                        || game.fixed[treasure as usize] == game.loc
                        || game.place[treasure as usize] == CARRIED)
                {
                    snarfed += 1;
                }
                if game.place[treasure as usize] == CARRIED {
                    movechest = true_0 != 0;
                    robplayer = true_0 != 0;
                }
            }
        }
        treasure += 1;
    }
    if game.tally == 1 as ::core::ffi::c_int
        && snarfed == 0 as ::core::ffi::c_int
        && game.place[CHEST as ::core::ffi::c_int as usize] == LOC_NOWHERE as ::core::ffi::c_int
        && (game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)
        && game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_BRIGHT
    {
        rspeak(PIRATE_SPOTTED as ::core::ffi::c_int as vocab_t);
        movechest = true_0 != 0;
    }
    if movechest {
        move_0(CHEST as ::core::ffi::c_int as obj_t, game.chloc);
        move_0(MESSAG as ::core::ffi::c_int as obj_t, game.chloc2);
        game.dloc[PIRATE as usize] = game.chloc;
        game.odloc[PIRATE as usize] = game.chloc;
        game.dseen[PIRATE as usize] = false_0;
    } else if game.odloc[PIRATE as usize] != game.dloc[PIRATE as usize]
        && randrange(&mut game, 100 as int32_t) < 20 as int32_t
    {
        rspeak(PIRATE_RUSTLES as ::core::ffi::c_int as vocab_t);
    }
    if robplayer {
        rspeak(PIRATE_POUNCES as ::core::ffi::c_int as vocab_t);
        let mut treasure_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while treasure_0 <= NOBJECTS {
            if (*(&raw const objects as *const object_t).offset(treasure_0 as isize)).is_treasure {
                if !(treasure_0 == PYRAMID as ::core::ffi::c_int
                    && (game.loc
                        == (*(&raw const objects as *const object_t)
                            .offset(PYRAMID as ::core::ffi::c_int as isize))
                        .plac
                        || game.loc
                            == (*(&raw const objects as *const object_t)
                                .offset(EMERALD as ::core::ffi::c_int as isize))
                            .plac))
                {
                    if (game.place[treasure_0 as usize] == game.loc
                        || game.fixed[treasure_0 as usize] == game.loc)
                        && game.fixed[treasure_0 as usize] == IS_FREE
                    {
                        carry(treasure_0 as obj_t, game.loc);
                    }
                    if game.place[treasure_0 as usize] == CARRIED {
                        drop_0(&mut game, treasure_0 as obj_t, game.chloc);
                    }
                }
            }
            treasure_0 += 1;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn dwarfmove() -> bool {
    let mut kk: ::core::ffi::c_int = 0;
    let mut stick: ::core::ffi::c_int = 0;
    let mut attack: ::core::ffi::c_int = 0;
    let mut tk: [loc_t; 21] = [0; 21];
    if game.loc == LOC_NOWHERE as ::core::ffi::c_int
        || tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
        || tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.newloc as isize)
                as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0
    {
        return true_0 != 0;
    }
    if game.dflag == 0 as ::core::ffi::c_int {
        if game.loc >= LOC_MISTHALL as ::core::ffi::c_int
            && !(tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                5 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
                || tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    7 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
                    != 0)
        {
            game.dflag = 1 as ::core::ffi::c_int;
        }
        return true_0 != 0;
    }
    if game.dflag == 1 as ::core::ffi::c_int {
        if !(game.loc >= LOC_MISTHALL as ::core::ffi::c_int
            && !(tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                5 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
                || tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    7 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
                    != 0))
            || randrange(&mut game, 100 as int32_t) < 95 as int32_t
                && (!tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    4 as ::core::ffi::c_int,
                ) || randrange(&mut game, 100 as int32_t) < 85 as int32_t)
        {
            return true_0 != 0;
        }
        game.dflag = 2 as ::core::ffi::c_int;
        let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i <= 2 as ::core::ffi::c_int {
            let mut j: ::core::ffi::c_int = 1 as ::core::ffi::c_int
                + randrange(&mut game, NDWARVES as int32_t - 1 as int32_t) as ::core::ffi::c_int;
            if randrange(&mut game, 100 as int32_t) < 50 as int32_t {
                game.dloc[j as usize] = 0 as ::core::ffi::c_int as loc_t;
            }
            i += 1;
        }
        let mut i_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i_0 <= NDWARVES - 1 as ::core::ffi::c_int {
            if game.dloc[i_0 as usize] == game.loc {
                game.dloc[i_0 as usize] = LOC_NUGGET as ::core::ffi::c_int as loc_t;
            }
            game.odloc[i_0 as usize] = game.dloc[i_0 as usize];
            i_0 += 1;
        }
        rspeak(DWARF_RAN as ::core::ffi::c_int as vocab_t);
        drop_0(&mut game, AXE as ::core::ffi::c_int as obj_t, game.loc);
        return true_0 != 0;
    }
    game.dtotal = 0 as ::core::ffi::c_int;
    attack = 0 as ::core::ffi::c_int;
    stick = 0 as ::core::ffi::c_int;
    let mut i_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i_1 <= NDWARVES {
        if !(game.dloc[i_1 as usize] == 0 as ::core::ffi::c_int) {
            let mut j_0: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
            kk = *(&raw const tkey as *const ::core::ffi::c_long)
                .offset(game.dloc[i_1 as usize] as isize) as ::core::ffi::c_int;
            if kk != 0 as ::core::ffi::c_int {
                loop {
                    let mut desttype: desttype_t =
                        (*(&raw const travel as *const travelop_t).offset(kk as isize)).desttype;
                    game.newloc = (*(&raw const travel as *const travelop_t).offset(kk as isize))
                        .destval as loc_t;
                    if !(desttype as ::core::ffi::c_uint
                        != dest_goto as ::core::ffi::c_int as ::core::ffi::c_uint)
                    {
                        if game.newloc >= LOC_MISTHALL as ::core::ffi::c_int
                            && !(tstbit(
                                *(&raw mut conditions as *mut ::core::ffi::c_long)
                                    .offset(game.newloc as isize)
                                    as ::core::ffi::c_int,
                                5 as ::core::ffi::c_int,
                            ) as ::core::ffi::c_int
                                != 0
                                || tstbit(
                                    *(&raw mut conditions as *mut ::core::ffi::c_long)
                                        .offset(game.newloc as isize)
                                        as ::core::ffi::c_int,
                                    7 as ::core::ffi::c_int,
                                ) as ::core::ffi::c_int
                                    != 0)
                        {
                            if !(game.newloc == game.odloc[i_1 as usize]) {
                                if !(j_0 > 1 as ::core::ffi::c_uint
                                    && game.newloc
                                        == tk[j_0.wrapping_sub(1 as ::core::ffi::c_uint) as usize])
                                {
                                    if !(j_0 as usize
                                        >= (::core::mem::size_of::<[loc_t; 21]>() as usize)
                                            .wrapping_div(::core::mem::size_of::<loc_t>() as usize)
                                            .wrapping_sub(1 as usize))
                                    {
                                        if !(game.newloc == game.dloc[i_1 as usize]) {
                                            if !tstbit(
                                                *(&raw mut conditions as *mut ::core::ffi::c_long)
                                                    .offset(game.newloc as isize)
                                                    as ::core::ffi::c_int,
                                                8 as ::core::ffi::c_int,
                                            ) {
                                                if !(i_1 == PIRATE
                                                    && tstbit(
                                                        *(&raw mut conditions
                                                            as *mut ::core::ffi::c_long)
                                                            .offset(game.newloc as isize)
                                                            as ::core::ffi::c_int,
                                                        3 as ::core::ffi::c_int,
                                                    )
                                                        as ::core::ffi::c_int
                                                        != 0)
                                                {
                                                    if !(*(&raw const travel as *const travelop_t)
                                                        .offset(kk as isize))
                                                    .nodwarves
                                                    {
                                                        let fresh0 = j_0;
                                                        j_0 = j_0.wrapping_add(1);
                                                        tk[fresh0 as usize] = game.newloc;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let fresh1 = kk;
                    kk = kk + 1;
                    if (*(&raw const travel as *const travelop_t).offset(fresh1 as isize)).stop {
                        break;
                    }
                }
            }
            tk[j_0 as usize] = game.odloc[i_1 as usize];
            if j_0 >= 2 as ::core::ffi::c_uint {
                j_0 = j_0.wrapping_sub(1);
            }
            j_0 = (1 as int32_t + randrange(&mut game, j_0 as int32_t)) as ::core::ffi::c_uint;
            game.odloc[i_1 as usize] = game.dloc[i_1 as usize];
            game.dloc[i_1 as usize] = tk[j_0 as usize];
            game.dseen[i_1 as usize] = (game.dseen[i_1 as usize] != 0
                && (game.loc >= LOC_MISTHALL as ::core::ffi::c_int
                    && !(tstbit(
                        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                            as ::core::ffi::c_int,
                        5 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int
                        != 0
                        || tstbit(
                            *(&raw mut conditions as *mut ::core::ffi::c_long)
                                .offset(game.loc as isize)
                                as ::core::ffi::c_int,
                            7 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_int
                            != 0))
                || (game.dloc[i_1 as usize] == game.loc || game.odloc[i_1 as usize] == game.loc))
                as ::core::ffi::c_int;
            if !(game.dseen[i_1 as usize] == 0) {
                game.dloc[i_1 as usize] = game.loc;
                if !spotted_by_pirate(i_1) {
                    game.dtotal += 1;
                    if game.odloc[i_1 as usize] == game.dloc[i_1 as usize] {
                        attack += 1;
                        if game.knfloc >= 0 as ::core::ffi::c_int {
                            game.knfloc = game.loc as ::core::ffi::c_int;
                        }
                        if randrange(&mut game, 1000 as int32_t)
                            < 95 as int32_t * (game.dflag as int32_t - 2 as int32_t)
                        {
                            stick += 1;
                        }
                    }
                }
            }
        }
        i_1 += 1;
    }
    if game.dtotal == 0 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    rspeak(
        if game.dtotal == 1 as ::core::ffi::c_int {
            DWARF_SINGLE as ::core::ffi::c_int as vocab_t
        } else {
            DWARF_PACK as ::core::ffi::c_int as vocab_t
        },
        game.dtotal,
    );
    if attack == 0 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    if game.dflag == 2 as ::core::ffi::c_int {
        game.dflag = 3 as ::core::ffi::c_int;
    }
    if attack > 1 as ::core::ffi::c_int {
        rspeak(THROWN_KNIVES as ::core::ffi::c_int as vocab_t, attack);
        rspeak(
            if stick > 1 as ::core::ffi::c_int {
                MULTIPLE_HITS as ::core::ffi::c_int as vocab_t
            } else if stick == 1 as ::core::ffi::c_int {
                ONE_HIT as ::core::ffi::c_int as vocab_t
            } else {
                NONE_HIT as ::core::ffi::c_int as vocab_t
            },
            stick,
        );
    } else {
        rspeak(KNIFE_THROWN as ::core::ffi::c_int as vocab_t);
        rspeak(if stick != 0 {
            GETS_YOU as ::core::ffi::c_int as vocab_t
        } else {
            MISSES_YOU as ::core::ffi::c_int as vocab_t
        });
    }
    if stick == 0 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    game.oldlc2 = game.loc;
    return false_0 != 0;
}
unsafe extern "C" fn croak() {
    let mut query: *const ::core::ffi::c_char =
        (*(&raw const obituaries as *const obituary_t).offset(game.numdie as isize)).query;
    let mut yes_response: *const ::core::ffi::c_char =
        (*(&raw const obituaries as *const obituary_t).offset(game.numdie as isize)).yes_response;
    game.numdie += 1;
    if game.closng {
        rspeak(DEATH_CLOSING as ::core::ffi::c_int as vocab_t);
        terminate(&game, Termination::EndGame);
    } else if !yes(
        query,
        yes_response,
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(OK_MAN as ::core::ffi::c_int as isize),
    ) || game.numdie == NDEATHS
    {
        terminate(&game, Termination::EndGame);
    } else {
        game.place[OIL as ::core::ffi::c_int as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
        game.place[WATER as ::core::ffi::c_int as usize] =
            game.place[OIL as ::core::ffi::c_int as usize];
        if game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED {
            game.prop[LAMP as ::core::ffi::c_int as usize] = LAMP_DARK;
        }
        let mut j: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while j <= NOBJECTS {
            let mut i: ::core::ffi::c_int = NOBJECTS + 1 as ::core::ffi::c_int - j;
            if game.place[i as usize] == CARRIED {
                drop_0(&mut game, 
                    i as obj_t,
                    if i == LAMP as ::core::ffi::c_int {
                        LOC_START as ::core::ffi::c_int as loc_t
                    } else {
                        game.oldlc2
                    },
                );
            }
            j += 1;
        }
        game.newloc = LOC_BUILDING as ::core::ffi::c_int as loc_t;
        game.loc = game.newloc;
        game.oldloc = game.loc;
    };
}
unsafe extern "C" fn describe_location() {
    let mut msg: *const ::core::ffi::c_char = (*(&raw const locations as *const location_t)
        .offset(game.loc as isize))
    .description
    .small;
    if game.abbrev[game.loc as usize] % game.abbnum == 0 as ::core::ffi::c_int || msg.is_null() {
        msg = (*(&raw const locations as *const location_t).offset(game.loc as isize))
            .description
            .big;
    }
    if !tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        8 as ::core::ffi::c_int,
    ) && (!tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
        || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)))
    {
        msg = *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char)
            .offset(PITCH_DARK as ::core::ffi::c_int as isize);
    }
    if game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED {
        rspeak(TAME_BEAR as ::core::ffi::c_int as vocab_t);
    }
    speak(msg);
    if game.loc == LOC_Y2 as ::core::ffi::c_int
        && randrange(&mut game, 100 as int32_t) < 25 as int32_t
        && !game.closng
    {
        rspeak(SAYS_PLUGH as ::core::ffi::c_int as vocab_t);
    }
}
unsafe extern "C" fn traveleq(mut a: ::core::ffi::c_int, mut b: ::core::ffi::c_int) -> bool {
    return (*(&raw const travel as *const travelop_t).offset(a as isize)).condtype
        == (*(&raw const travel as *const travelop_t).offset(b as isize)).condtype
        && (*(&raw const travel as *const travelop_t).offset(a as isize)).condarg1
            == (*(&raw const travel as *const travelop_t).offset(b as isize)).condarg1
        && (*(&raw const travel as *const travelop_t).offset(a as isize)).condarg2
            == (*(&raw const travel as *const travelop_t).offset(b as isize)).condarg2
        && (*(&raw const travel as *const travelop_t).offset(a as isize)).desttype
            as ::core::ffi::c_uint
            == (*(&raw const travel as *const travelop_t).offset(b as isize)).desttype
                as ::core::ffi::c_uint
        && (*(&raw const travel as *const travelop_t).offset(a as isize)).destval
            == (*(&raw const travel as *const travelop_t).offset(b as isize)).destval;
}
unsafe extern "C" fn playermove(mut motion: ::core::ffi::c_int) {
    let mut scratchloc: ::core::ffi::c_int = 0;
    let mut travel_entry: ::core::ffi::c_int = *(&raw const tkey as *const ::core::ffi::c_long)
        .offset(game.loc as isize)
        as ::core::ffi::c_int;
    game.newloc = game.loc;
    if travel_entry == 0 as ::core::ffi::c_int {
        bug(
            LOCATION_HAS_NO_TRAVEL_ENTRIES,
            b"LOCATION_HAS_NO_TRAVEL_ENTRIES\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if motion == NUL as ::core::ffi::c_int {
        return;
    } else if motion == BACK as ::core::ffi::c_int {
        motion = game.oldloc as ::core::ffi::c_int;
        if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(motion as isize)
                as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
        ) {
            motion = game.oldlc2 as ::core::ffi::c_int;
        }
        game.oldlc2 = game.oldloc;
        game.oldloc = game.loc;
        if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
        ) {
            rspeak(TWIST_TURN as ::core::ffi::c_int as vocab_t);
            return;
        }
        if motion == game.loc {
            rspeak(FORGOT_PATH as ::core::ffi::c_int as vocab_t);
            return;
        }
        let mut te_tmp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        loop {
            let mut desttype: desttype_t =
                (*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).desttype;
            scratchloc = (*(&raw const travel as *const travelop_t).offset(travel_entry as isize))
                .destval as ::core::ffi::c_int;
            if desttype as ::core::ffi::c_uint
                != dest_goto as ::core::ffi::c_int as ::core::ffi::c_uint
                || scratchloc != motion
            {
                if desttype as ::core::ffi::c_uint
                    == dest_goto as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if tstbit(
                        *(&raw mut conditions as *mut ::core::ffi::c_long)
                            .offset(scratchloc as isize)
                            as ::core::ffi::c_int,
                        8 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int
                        != 0
                        && (*(&raw const travel as *const travelop_t).offset(
                            *(&raw const tkey as *const ::core::ffi::c_long)
                                .offset(scratchloc as isize) as isize,
                        ))
                        .destval
                            == motion as ::core::ffi::c_long
                    {
                        te_tmp = travel_entry;
                    }
                }
                if !(*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).stop {
                    travel_entry += 1;
                    continue;
                } else {
                    travel_entry = te_tmp;
                    if travel_entry == 0 as ::core::ffi::c_int {
                        rspeak(NOT_CONNECTED as ::core::ffi::c_int as vocab_t);
                        return;
                    }
                }
            }
            motion = (*(&raw const travel as *const travelop_t).offset(travel_entry as isize))
                .motion as ::core::ffi::c_int;
            travel_entry = *(&raw const tkey as *const ::core::ffi::c_long)
                .offset(game.loc as isize) as ::core::ffi::c_int;
            break;
        }
    } else if motion == LOOK as ::core::ffi::c_int {
        if game.detail < 3 as ::core::ffi::c_int {
            rspeak(NO_MORE_DETAIL as ::core::ffi::c_int as vocab_t);
        }
        game.detail += 1;
        game.wzdark = false_0 != 0;
        game.abbrev[game.loc as usize] = 0 as ::core::ffi::c_int;
        return;
    } else if motion == CAVE as ::core::ffi::c_int {
        rspeak(
            if (tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                5 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
                || tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    7 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
                    != 0)
                && game.loc != LOC_GRATE as ::core::ffi::c_int
            {
                FOLLOW_STREAM as ::core::ffi::c_int as vocab_t
            } else {
                NEED_DETAIL as ::core::ffi::c_int as vocab_t
            },
        );
        return;
    } else {
        game.oldlc2 = game.oldloc;
        game.oldloc = game.loc;
    }
    while !((*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).motion
        == 1 as ::core::ffi::c_long
        || (*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).motion
            == motion as ::core::ffi::c_long)
    {
        if (*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).stop {
            match motion {
                43 | 44 | 46 | 45 | 47 | 50 | 49 | 48 | 29 | 30 => {
                    rspeak(BAD_DIRECTION as ::core::ffi::c_int as vocab_t);
                }
                7 | 36 | 37 => {
                    rspeak(UNSURE_FACING as ::core::ffi::c_int as vocab_t);
                }
                11 | 19 => {
                    rspeak(NO_INOUT_HERE as ::core::ffi::c_int as vocab_t);
                }
                62 | 65 => {
                    rspeak(NOTHING_HAPPENS as ::core::ffi::c_int as vocab_t);
                }
                17 => {
                    rspeak(WHICH_WAY as ::core::ffi::c_int as vocab_t);
                }
                _ => {
                    rspeak(CANT_APPLY as ::core::ffi::c_int as vocab_t);
                }
            }
            return;
        }
        travel_entry += 1;
    }
    loop {
        loop {
            let mut condtype: condtype_t = (*(&raw const travel as *const travelop_t)
                .offset(travel_entry as isize))
            .condtype as condtype_t;
            let mut condarg1: ::core::ffi::c_int = (*(&raw const travel as *const travelop_t)
                .offset(travel_entry as isize))
            .condarg1 as ::core::ffi::c_int;
            let mut condarg2: ::core::ffi::c_int = (*(&raw const travel as *const travelop_t)
                .offset(travel_entry as isize))
            .condarg2 as ::core::ffi::c_int;
            if (condtype as ::core::ffi::c_uint)
                < cond_not as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if condtype as ::core::ffi::c_uint
                    == cond_goto as ::core::ffi::c_int as ::core::ffi::c_uint
                    || condtype as ::core::ffi::c_uint
                        == cond_pct as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if condarg1 == 0 as ::core::ffi::c_int
                        || randrange(&mut game, 100 as int32_t) < condarg1 as int32_t
                    {
                        break;
                    }
                } else if game.place[condarg1 as usize] == CARRIED
                    || condtype as ::core::ffi::c_uint
                        == cond_with as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (game.place[condarg1 as usize] == game.loc
                            || game.fixed[condarg1 as usize] == game.loc)
                {
                    break;
                }
            } else if game.prop[condarg1 as usize] != condarg2 {
                break;
            }
            let mut te_tmp_0: ::core::ffi::c_int = travel_entry;
            loop {
                if (*(&raw const travel as *const travelop_t).offset(te_tmp_0 as isize)).stop {
                    bug(
                        CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION,
                        b"CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                te_tmp_0 += 1;
                if !traveleq(travel_entry, te_tmp_0) {
                    break;
                }
            }
            travel_entry = te_tmp_0;
        }
        let mut desttype_0: desttype_t =
            (*(&raw const travel as *const travelop_t).offset(travel_entry as isize)).desttype;
        game.newloc = (*(&raw const travel as *const travelop_t).offset(travel_entry as isize))
            .destval as loc_t;
        if desttype_0 as ::core::ffi::c_uint
            == dest_goto as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
        if desttype_0 as ::core::ffi::c_uint
            == dest_speak as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            rspeak(game.newloc as vocab_t);
            game.newloc = game.loc;
            return;
        } else {
            match game.newloc {
                1 => {
                    game.newloc = (if game.loc == LOC_PLOVER as ::core::ffi::c_int {
                        LOC_ALCOVE as ::core::ffi::c_int
                    } else {
                        LOC_PLOVER as ::core::ffi::c_int
                    }) as loc_t;
                    if game.holdng > 1 as ::core::ffi::c_int
                        || game.holdng == 1 as ::core::ffi::c_int
                            && !(game.place[EMERALD as ::core::ffi::c_int as usize] == CARRIED)
                    {
                        game.newloc = game.loc;
                        rspeak(MUST_DROP as ::core::ffi::c_int as vocab_t);
                    }
                    return;
                }
                2 => {
                    drop_0(&mut game, EMERALD as ::core::ffi::c_int as obj_t, game.loc);
                    let mut te_tmp_1: ::core::ffi::c_int = travel_entry;
                    loop {
                        if (*(&raw const travel as *const travelop_t).offset(te_tmp_1 as isize))
                            .stop
                        {
                            bug(
                                CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION,
                                b"CONDITIONAL_TRAVEL_ENTRY_WITH_NO_ALTERATION\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                        te_tmp_1 += 1;
                        if !traveleq(travel_entry, te_tmp_1) {
                            break;
                        }
                    }
                    travel_entry = te_tmp_1;
                }
                3 => {
                    if game.prop[TROLL as ::core::ffi::c_int as usize] == TROLL_PAIDONCE {
                        pspeak(
                            TROLL as ::core::ffi::c_int as vocab_t,
                            look,
                            true_0 != 0,
                            TROLL_PAIDONCE,
                        );
                        game.prop[TROLL as ::core::ffi::c_int as usize] = TROLL_UNPAID;
                        move_0(
                            TROLL2 as ::core::ffi::c_int as obj_t,
                            LOC_NOWHERE as ::core::ffi::c_int as loc_t,
                        );
                        move_0(TROLL2 as ::core::ffi::c_int as obj_t + NOBJECTS, IS_FREE);
                        move_0(
                            TROLL as ::core::ffi::c_int as obj_t,
                            (*(&raw const objects as *const object_t)
                                .offset(TROLL as ::core::ffi::c_int as isize))
                            .plac as loc_t,
                        );
                        move_0(
                            TROLL as ::core::ffi::c_int as obj_t + NOBJECTS,
                            (*(&raw const objects as *const object_t)
                                .offset(TROLL as ::core::ffi::c_int as isize))
                            .fixd as loc_t,
                        );
                        juggle(CHASM as ::core::ffi::c_int as obj_t);
                        game.newloc = game.loc;
                        return;
                    } else {
                        game.newloc = (*(&raw const objects as *const object_t)
                            .offset(TROLL as ::core::ffi::c_int as isize))
                        .plac as loc_t
                            + (*(&raw const objects as *const object_t)
                                .offset(TROLL as ::core::ffi::c_int as isize))
                            .fixd as loc_t
                            - game.loc;
                        if game.prop[TROLL as ::core::ffi::c_int as usize] == TROLL_UNPAID {
                            game.prop[TROLL as ::core::ffi::c_int as usize] = TROLL_PAIDONCE;
                        }
                        if !(game.place[BEAR as ::core::ffi::c_int as usize] == CARRIED) {
                            return;
                        }
                        state_change(CHASM as ::core::ffi::c_int as obj_t, BRIDGE_WRECKED);
                        game.prop[TROLL as ::core::ffi::c_int as usize] = TROLL_GONE;
                        drop_0(&mut game, BEAR as ::core::ffi::c_int as obj_t, game.newloc);
                        game.fixed[BEAR as ::core::ffi::c_int as usize] = IS_FIXED as loc_t;
                        game.prop[BEAR as ::core::ffi::c_int as usize] = BEAR_DEAD;
                        game.oldlc2 = game.newloc;
                        croak();
                        return;
                    }
                }
                _ => {
                    bug(
                        SPECIAL_TRAVEL_500_GT_L_GT_300_EXCEEDS_GOTO_LIST,
                        b"SPECIAL_TRAVEL_500_GT_L_GT_300_EXCEEDS_GOTO_LIST\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn lampcheck() {
    if game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_BRIGHT {
        game.limit -= 1;
    }
    if game.limit <= WARNTIME {
        if (game.place[BATTERY as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[BATTERY as ::core::ffi::c_int as usize] == game.loc
            || game.place[BATTERY as ::core::ffi::c_int as usize] == CARRIED)
            && game.prop[BATTERY as ::core::ffi::c_int as usize] == FRESH_BATTERIES
            && (game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
                || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)
        {
            rspeak(REPLACE_BATTERIES as ::core::ffi::c_int as vocab_t);
            game.prop[BATTERY as ::core::ffi::c_int as usize] = DEAD_BATTERIES;
            game.limit += BATTERYLIFE;
            game.lmwarn = false_0 != 0;
        } else if !game.lmwarn
            && (game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
                || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
                || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)
        {
            game.lmwarn = true_0 != 0;
            if game.prop[BATTERY as ::core::ffi::c_int as usize] == DEAD_BATTERIES {
                rspeak(MISSING_BATTERIES as ::core::ffi::c_int as vocab_t);
            } else if game.place[BATTERY as ::core::ffi::c_int as usize]
                == LOC_NOWHERE as ::core::ffi::c_int
            {
                rspeak(LAMP_DIM as ::core::ffi::c_int as vocab_t);
            } else {
                rspeak(GET_BATTERIES as ::core::ffi::c_int as vocab_t);
            }
        }
    }
    if game.limit == 0 as ::core::ffi::c_int {
        game.limit = -(1 as ::core::ffi::c_int) as turn_t;
        game.prop[LAMP as ::core::ffi::c_int as usize] = LAMP_DARK;
        if game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED
        {
            rspeak(LAMP_OUT as ::core::ffi::c_int as vocab_t);
        }
    }
}
unsafe extern "C" fn closecheck() -> bool {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < NTHRESHOLDS {
        if game.turns
            == (*(&raw const turn_thresholds as *const turn_threshold_t).offset(i as isize))
                .threshold
                + 1 as ::core::ffi::c_int
        {
            game.trnluz += (*(&raw const turn_thresholds as *const turn_threshold_t)
                .offset(i as isize))
            .point_loss;
            speak(
                (*(&raw const turn_thresholds as *const turn_threshold_t).offset(i as isize))
                    .message,
            );
        }
        i += 1;
    }
    if game.tally == 0 as ::core::ffi::c_int
        && (game.loc >= LOC_MISTHALL as ::core::ffi::c_int
            && !(tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                5 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
                != 0
                || tstbit(
                    *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                        as ::core::ffi::c_int,
                    7 as ::core::ffi::c_int,
                ) as ::core::ffi::c_int
                    != 0))
        && game.loc != LOC_Y2 as ::core::ffi::c_int
    {
        game.clock1 -= 1;
    }
    if game.clock1 == 0 as ::core::ffi::c_int {
        game.prop[GRATE as ::core::ffi::c_int as usize] = GRATE_CLOSED;
        game.prop[FISSURE as ::core::ffi::c_int as usize] = UNBRIDGED;
        let mut i_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i_0 <= NDWARVES {
            game.dseen[i_0 as usize] = false_0;
            game.dloc[i_0 as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
            i_0 += 1;
        }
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
        if game.prop[BEAR as ::core::ffi::c_int as usize] != BEAR_DEAD {
            move_0(
                BEAR as ::core::ffi::c_int as obj_t,
                LOC_NOWHERE as ::core::ffi::c_int as loc_t,
            );
        }
        game.prop[CHAIN as ::core::ffi::c_int as usize] = CHAIN_HEAP;
        game.fixed[CHAIN as ::core::ffi::c_int as usize] = IS_FREE as loc_t;
        game.prop[AXE as ::core::ffi::c_int as usize] = AXE_HERE;
        game.fixed[AXE as ::core::ffi::c_int as usize] = IS_FREE as loc_t;
        rspeak(CAVE_CLOSING as ::core::ffi::c_int as vocab_t);
        game.clock1 = -(1 as ::core::ffi::c_int) as turn_t;
        game.closng = true_0 != 0;
        return game.closed;
    } else if game.clock1 < 0 as ::core::ffi::c_int {
        game.clock2 -= 1;
    }
    if game.clock2 == 0 as ::core::ffi::c_int {
        game.prop[BOTTLE as ::core::ffi::c_int as usize] = put(
            BOTTLE as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            EMPTY_BOTTLE,
        ) as ::core::ffi::c_int;
        game.prop[PLANT as ::core::ffi::c_int as usize] = put(
            PLANT as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            PLANT_THIRSTY,
        ) as ::core::ffi::c_int;
        game.prop[OYSTER as ::core::ffi::c_int as usize] = put(
            OYSTER as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.prop[LAMP as ::core::ffi::c_int as usize] = put(
            LAMP as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            LAMP_DARK,
        ) as ::core::ffi::c_int;
        game.prop[ROD as ::core::ffi::c_int as usize] = put(
            ROD as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.prop[DWARF as ::core::ffi::c_int as usize] = put(
            DWARF as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        game.loc = LOC_NE as ::core::ffi::c_int as loc_t;
        game.oldloc = LOC_NE as ::core::ffi::c_int as loc_t;
        game.newloc = LOC_NE as ::core::ffi::c_int as loc_t;
        put(
            GRATE as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        put(
            SIGN as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        game.prop[SIGN as ::core::ffi::c_int as usize] = ENDGAME_SIGN;
        game.prop[SNAKE as ::core::ffi::c_int as usize] = put(
            SNAKE as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            SNAKE_CHASED,
        ) as ::core::ffi::c_int;
        game.prop[BIRD as ::core::ffi::c_int as usize] = put(
            BIRD as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            BIRD_CAGED,
        ) as ::core::ffi::c_int;
        game.prop[CAGE as ::core::ffi::c_int as usize] = put(
            CAGE as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.prop[ROD2 as ::core::ffi::c_int as usize] = put(
            ROD2 as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.prop[PILLOW as ::core::ffi::c_int as usize] = put(
            PILLOW as ::core::ffi::c_int as obj_t,
            LOC_SW as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.prop[MIRROR as ::core::ffi::c_int as usize] = put(
            MIRROR as ::core::ffi::c_int as obj_t,
            LOC_NE as ::core::ffi::c_int,
            STATE_FOUND,
        ) as ::core::ffi::c_int;
        game.fixed[MIRROR as ::core::ffi::c_int as usize] = LOC_SW as ::core::ffi::c_int as loc_t;
        let mut i_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        while i_1 <= NOBJECTS {
            if game.place[i_1 as usize] == CARRIED {
                move_0(i_1 as obj_t, LOC_NOWHERE as ::core::ffi::c_int as loc_t);
            }
            i_1 += 1;
        }
        rspeak(CAVE_CLOSED as ::core::ffi::c_int as vocab_t);
        game.closed = true_0 != 0;
        return game.closed;
    }
    lampcheck();
    return false_0 != 0;
}
unsafe extern "C" fn listobjects() {
    if !(!tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
        || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)))
    {
        game.abbrev[game.loc as usize] += 1;
        let mut current_block_11: u64;
        let mut i: ::core::ffi::c_int = game.atloc[game.loc as usize];
        while i != 0 as ::core::ffi::c_int {
            let mut obj: obj_t = i as obj_t;
            if obj > NOBJECTS {
                obj = (obj as ::core::ffi::c_int - NOBJECTS) as obj_t;
            }
            if !(obj == STEPS as ::core::ffi::c_int
                && game.place[NUGGET as ::core::ffi::c_int as usize] == CARRIED)
            {
                if game.prop[obj as usize] < 0 as ::core::ffi::c_int {
                    if game.closed {
                        current_block_11 = 6239978542346980191;
                    } else {
                        game.prop[obj as usize] = STATE_FOUND;
                        if obj == RUG as ::core::ffi::c_int {
                            game.prop[RUG as ::core::ffi::c_int as usize] = RUG_DRAGON;
                        }
                        if obj == CHAIN as ::core::ffi::c_int {
                            game.prop[CHAIN as ::core::ffi::c_int as usize] = CHAINING_BEAR;
                        }
                        game.tally -= 1;
                        current_block_11 = 1841672684692190573;
                    }
                } else {
                    current_block_11 = 1841672684692190573;
                }
                match current_block_11 {
                    6239978542346980191 => {}
                    _ => {
                        let mut kk: ::core::ffi::c_int = game.prop[obj as usize];
                        if obj == STEPS as ::core::ffi::c_int {
                            kk = if game.loc == game.fixed[STEPS as ::core::ffi::c_int as usize] {
                                STEPS_UP
                            } else {
                                STEPS_DOWN
                            };
                        }
                        pspeak(obj as vocab_t, look, true_0 != 0, kk);
                    }
                }
            }
            i = game.link[i as usize] as ::core::ffi::c_int;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn preprocess_command(mut command: *mut command_t) -> bool {
    if (*command).word[0 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
        == MOTION as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*command).word[0 as ::core::ffi::c_int as usize].id == ENTER as ::core::ffi::c_int
        && ((*command).word[1 as ::core::ffi::c_int as usize].id == STREAM as ::core::ffi::c_int
            || (*command).word[1 as ::core::ffi::c_int as usize].id == WATER as ::core::ffi::c_int)
    {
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
        }) == WATER as ::core::ffi::c_int
        {
            rspeak(FEET_WET as ::core::ffi::c_int as vocab_t);
        } else {
            rspeak(WHERE_QUERY as ::core::ffi::c_int as vocab_t);
        }
    } else {
        if (*command).word[0 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
            == OBJECT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*command).word[1 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
                == ACTION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut stage: command_word_t = (*command).word[0 as ::core::ffi::c_int as usize];
                (*command).word[0 as ::core::ffi::c_int as usize] =
                    (*command).word[1 as ::core::ffi::c_int as usize];
                (*command).word[1 as ::core::ffi::c_int as usize] = stage;
            }
            if (*command).word[0 as ::core::ffi::c_int as usize].id == GRATE as ::core::ffi::c_int {
                (*command).word[0 as ::core::ffi::c_int as usize].type_0 = MOTION;
                if game.loc == LOC_START as ::core::ffi::c_int
                    || game.loc == LOC_VALLEY as ::core::ffi::c_int
                    || game.loc == LOC_SLIT as ::core::ffi::c_int
                {
                    (*command).word[0 as ::core::ffi::c_int as usize].id =
                        DEPRESSION as ::core::ffi::c_int as vocab_t;
                }
                if game.loc == LOC_COBBLE as ::core::ffi::c_int
                    || game.loc == LOC_DEBRIS as ::core::ffi::c_int
                    || game.loc == LOC_AWKWARD as ::core::ffi::c_int
                    || game.loc == LOC_BIRD as ::core::ffi::c_int
                    || game.loc == LOC_PITTOP as ::core::ffi::c_int
                {
                    (*command).word[0 as ::core::ffi::c_int as usize].id =
                        ENTRANCE as ::core::ffi::c_int as vocab_t;
                }
            }
            if ((*command).word[0 as ::core::ffi::c_int as usize].id == WATER as ::core::ffi::c_int
                || (*command).word[0 as ::core::ffi::c_int as usize].id
                    == OIL as ::core::ffi::c_int)
                && ((*command).word[1 as ::core::ffi::c_int as usize].id
                    == PLANT as ::core::ffi::c_int
                    || (*command).word[1 as ::core::ffi::c_int as usize].id
                        == DOOR as ::core::ffi::c_int)
            {
                if game.place[(*command).word[1 as ::core::ffi::c_int as usize].id as usize]
                    == game.loc
                    || game.fixed[(*command).word[1 as ::core::ffi::c_int as usize].id as usize]
                        == game.loc
                {
                    (*command).word[1 as ::core::ffi::c_int as usize] =
                        (*command).word[0 as ::core::ffi::c_int as usize];
                    (*command).word[0 as ::core::ffi::c_int as usize].id =
                        POUR as ::core::ffi::c_int as vocab_t;
                    (*command).word[0 as ::core::ffi::c_int as usize].type_0 = ACTION;
                    strncpy(
                        &raw mut (*(&raw mut (*command).word as *mut command_word_t)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .raw as *mut ::core::ffi::c_char,
                        b"pour\0" as *const u8 as *const ::core::ffi::c_char,
                        (LINESIZE - 1 as ::core::ffi::c_int) as size_t,
                    );
                }
            }
            if (*command).word[0 as ::core::ffi::c_int as usize].id == CAGE as ::core::ffi::c_int
                && (*command).word[1 as ::core::ffi::c_int as usize].id
                    == BIRD as ::core::ffi::c_int
                && (game.place[CAGE as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[CAGE as ::core::ffi::c_int as usize] == game.loc
                    || game.place[CAGE as ::core::ffi::c_int as usize] == CARRIED)
                && (game.place[BIRD as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[BIRD as ::core::ffi::c_int as usize] == game.loc
                    || game.place[BIRD as ::core::ffi::c_int as usize] == CARRIED)
            {
                (*command).word[0 as ::core::ffi::c_int as usize].id =
                    CARRY as ::core::ffi::c_int as vocab_t;
                (*command).word[0 as ::core::ffi::c_int as usize].type_0 = ACTION;
            }
        }
        if (*command).word[0 as ::core::ffi::c_int as usize].type_0 as ::core::ffi::c_uint
            == NO_WORD_TYPE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*command).word[0 as ::core::ffi::c_int as usize].type_0 = MOTION;
        }
        (*command).state = PREPROCESSED;
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn do_move() -> bool {
    if (tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.newloc as isize)
            as ::core::ffi::c_int,
        5 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        != 0
        || tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.newloc as isize)
                as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
            != 0)
        && game.newloc != 0 as ::core::ffi::c_int
        && game.closng as ::core::ffi::c_int != 0
    {
        rspeak(EXIT_CLOSED as ::core::ffi::c_int as vocab_t);
        game.newloc = game.loc;
        if !game.panic {
            game.clock2 = PANICTIME as turn_t;
        }
        game.panic = true_0 != 0;
    }
    if game.newloc != game.loc
        && !tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
        )
        && !tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        )
    {
        let mut i: size_t = 1 as size_t;
        while i <= (NDWARVES - 1 as ::core::ffi::c_int) as size_t {
            if game.odloc[i as usize] == game.newloc && game.dseen[i as usize] != 0 {
                game.newloc = game.loc;
                rspeak(DWARF_BLOCK as ::core::ffi::c_int as vocab_t);
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
    }
    game.loc = game.newloc;
    if !dwarfmove() {
        croak();
    }
    if game.loc == LOC_NOWHERE as ::core::ffi::c_int {
        croak();
    }
    if !tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        8 as ::core::ffi::c_int,
    ) && (!tstbit(
        *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
            as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
        || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
            || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED)))
        && game.wzdark as ::core::ffi::c_int != 0
        && randrange(&mut game, 100 as int32_t) < 35 as int32_t
    {
        rspeak(PIT_FALL as ::core::ffi::c_int as vocab_t);
        game.oldlc2 = game.loc;
        croak();
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn do_command() -> bool {
    static mut command: command_t = command_t {
        part: unknown,
        word: [command_word_t {
            raw: [0; 1024],
            id: 0,
            type_0: NO_WORD_TYPE,
        }; 2],
        verb: 0,
        obj: 0,
        state: EMPTY,
    };
    clear_command(&raw mut command);
    while command.state as ::core::ffi::c_uint
        != EXECUTED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        describe_location();
        if tstbit(
            *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                as ::core::ffi::c_int,
            8 as ::core::ffi::c_int,
        ) {
            playermove(HERE as ::core::ffi::c_int);
            return true_0 != 0;
        }
        listobjects();
        clear_command(&raw mut command);
        while command.state as ::core::ffi::c_uint
            <= GIVEN as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if game.closed {
                if game.prop[OYSTER as ::core::ffi::c_int as usize] < 0 as ::core::ffi::c_int
                    && game.place[OYSTER as ::core::ffi::c_int as usize] == CARRIED
                {
                    pspeak(
                        OYSTER as ::core::ffi::c_int as vocab_t,
                        look,
                        true_0 != 0,
                        1 as ::core::ffi::c_int,
                    );
                }
                let mut i: size_t = 1 as size_t;
                while i <= NOBJECTS as size_t {
                    if game.place[i as usize] == CARRIED
                        && game.prop[i as usize] < 0 as ::core::ffi::c_int
                    {
                        game.prop[i as usize] = -(1 as ::core::ffi::c_int) - game.prop[i as usize];
                    }
                    i = i.wrapping_add(1);
                }
            }
            game.wzdark = !tstbit(
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(game.loc as isize)
                    as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) && (game.prop[LAMP as ::core::ffi::c_int as usize] == LAMP_DARK
                || !(game.place[LAMP as ::core::ffi::c_int as usize] == game.loc
                    || game.fixed[LAMP as ::core::ffi::c_int as usize] == game.loc
                    || game.place[LAMP as ::core::ffi::c_int as usize] == CARRIED));
            if game.knfloc != LOC_NOWHERE as ::core::ffi::c_int && game.knfloc != game.loc {
                game.knfloc = LOC_NOWHERE as ::core::ffi::c_int;
            }
            while (command.state as ::core::ffi::c_uint)
                < PREPROCESSED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                checkhints();
                if !get_command_input(&raw mut command) {
                    return false_0 != 0;
                }
                game.turns += 1;
                preprocess_command(&raw mut command);
            }
            if closecheck() {
                return true_0 != 0;
            }
            while command.state as ::core::ffi::c_uint
                == PREPROCESSED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                command.state = PROCESSING;
                if command.word[0 as ::core::ffi::c_int as usize].id == WORD_NOT_FOUND {
                    sspeak(
                        DONT_KNOW as ::core::ffi::c_int,
                        &raw mut (*(&raw mut command.word as *mut command_word_t)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .raw as *mut ::core::ffi::c_char,
                    );
                    clear_command(&raw mut command);
                } else {
                    if strncasecmp(
                        &raw mut (*(&raw mut command.word as *mut command_word_t)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .raw as *mut ::core::ffi::c_char,
                        b"west\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                    ) == 0 as ::core::ffi::c_int
                    {
                        game.iwest += 1;
                        if game.iwest == 10 as ::core::ffi::c_int {
                            rspeak(W_IS_WEST as ::core::ffi::c_int as vocab_t);
                        }
                    }
                    if strncasecmp(
                        &raw mut (*(&raw mut command.word as *mut command_word_t)
                            .offset(0 as ::core::ffi::c_int as isize))
                        .raw as *mut ::core::ffi::c_char,
                        b"go\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t,
                    ) == 0 as ::core::ffi::c_int
                        && command.word[1 as ::core::ffi::c_int as usize].id != WORD_EMPTY
                    {
                        game.igo += 1;
                        if game.igo == 10 as ::core::ffi::c_int {
                            rspeak(GO_UNNEEDED as ::core::ffi::c_int as vocab_t);
                        }
                    }
                    match command.word[0 as ::core::ffi::c_int as usize].type_0
                        as ::core::ffi::c_uint
                    {
                        1 => {
                            playermove(
                                command.word[0 as ::core::ffi::c_int as usize].id
                                    as ::core::ffi::c_int,
                            );
                            command.state = EXECUTED;
                            continue;
                        }
                        2 => {
                            command.part = unknown;
                            command.obj =
                                command.word[0 as ::core::ffi::c_int as usize].id as obj_t;
                        }
                        3 => {
                            if command.word[1 as ::core::ffi::c_int as usize].type_0
                                as ::core::ffi::c_uint
                                == NUMERIC as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                command.part = transitive;
                            } else {
                                command.part = intransitive;
                            }
                            command.verb =
                                command.word[0 as ::core::ffi::c_int as usize].id as verb_t;
                        }
                        4 => {
                            if !settings.oldstyle {
                                sspeak(
                                    DONT_KNOW as ::core::ffi::c_int,
                                    &raw mut (*(&raw mut command.word as *mut command_word_t)
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .raw
                                        as *mut ::core::ffi::c_char,
                                );
                                clear_command(&raw mut command);
                                continue;
                            }
                        }
                        _ => {
                            bug(
                                VOCABULARY_TYPE_N_OVER_1000_NOT_BETWEEN_0_AND_3,
                                b"VOCABULARY_TYPE_N_OVER_1000_NOT_BETWEEN_0_AND_3\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    match action(command) as ::core::ffi::c_uint {
                        0 => {
                            command.state = EXECUTED;
                        }
                        1 => {
                            playermove(NUL as ::core::ffi::c_int);
                            command.state = EXECUTED;
                        }
                        5 => {
                            command.word[0 as ::core::ffi::c_int as usize] =
                                command.word[1 as ::core::ffi::c_int as usize];
                            command.word[1 as ::core::ffi::c_int as usize] = empty_command_word;
                            command.state = PREPROCESSED;
                        }
                        6 => {
                            command.word[0 as ::core::ffi::c_int as usize].raw
                                [0 as ::core::ffi::c_int as usize] = ({
                                let mut __res: ::core::ffi::c_int = 0;
                                if ::core::mem::size_of::<::core::ffi::c_char>() as usize
                                    > 1 as usize
                                {
                                    if 0 != 0 {
                                        let mut __c: ::core::ffi::c_int =
                                            command.word[0 as ::core::ffi::c_int as usize].raw
                                                [0 as ::core::ffi::c_int as usize]
                                                as ::core::ffi::c_int;
                                        __res = (if __c < -(128 as ::core::ffi::c_int)
                                            || __c > 255 as ::core::ffi::c_int
                                        {
                                            __c as __int32_t
                                        } else {
                                            *(*__ctype_toupper_loc()).offset(__c as isize)
                                        })
                                            as ::core::ffi::c_int;
                                    } else {
                                        __res = toupper(
                                            command.word[0 as ::core::ffi::c_int as usize].raw
                                                [0 as ::core::ffi::c_int as usize]
                                                as ::core::ffi::c_int,
                                        );
                                    }
                                } else {
                                    __res = *(*__ctype_toupper_loc()).offset(
                                        command.word[0 as ::core::ffi::c_int as usize].raw
                                            [0 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_int
                                            as isize,
                                    )
                                        as ::core::ffi::c_int;
                                }
                                __res
                            })
                                as ::core::ffi::c_char;
                            sspeak(
                                DO_WHAT as ::core::ffi::c_int,
                                &raw mut (*(&raw mut command.word as *mut command_word_t)
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .raw as *mut ::core::ffi::c_char,
                            );
                            command.obj = NO_OBJECT as ::core::ffi::c_int as obj_t;
                            command.state = GIVEN;
                        }
                        4 => {
                            command.state = GIVEN;
                        }
                        7 => {
                            rspeak(DWARVES_AWAKEN as ::core::ffi::c_int as vocab_t);
                            terminate(&game, Termination::EndGame);
                        }
                        3 => {
                            clear_command(&raw mut command);
                        }
                        2 => {}
                        _ => {
                            bug(
                                ACTION_RETURNED_PHASE_CODE_BEYOND_END_OF_SWITCH,
                                b"ACTION_RETURNED_PHASE_CODE_BEYOND_END_OF_SWITCH\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    return true_0 != 0;
}
pub fn main() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        ::std::process::exit(main_0(
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}
