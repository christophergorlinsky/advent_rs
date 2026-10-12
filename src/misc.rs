use ::c2rust_bitfields;
pub use crate::src::advent::Game as game_t;
use crate::src::globals::game;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn isatty(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fputc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn readline(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn add_history(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static objects: [object_t; 0];
    static mut arbitrary_messages: [*const ::core::ffi::c_char; 0];
    static mut conditions: [::core::ffi::c_long; 0];
    static motions: [motion_t; 0];
    static actions: [action_t; 0];
    static mut ignore: *const ::core::ffi::c_char;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type __int32_t = i32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type ssize_t = __ssize_t;
pub type size_t = usize;
pub type int32_t = __int32_t;
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
pub const EXIT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vprintf(
    mut __fmt: *const ::core::ffi::c_char,
    mut __arg: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    return vfprintf(stdout, __fmt, __arg.as_va_list());
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn tolower(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const NOBJECTS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const NMOTIONS: ::core::ffi::c_int = 76 as ::core::ffi::c_int;
pub const NACTIONS: ::core::ffi::c_int = 58 as ::core::ffi::c_int;
pub const LCG_A: ::core::ffi::c_long = 1093 as ::core::ffi::c_long;
pub const LCG_C: ::core::ffi::c_long = 221587 as ::core::ffi::c_long;
pub const LCG_M: ::core::ffi::c_long = 1048576 as ::core::ffi::c_long;
pub const LINESIZE: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const TOKLEN: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const NDWARVES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const WORD_NOT_FOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const WORD_EMPTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CARRIED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
unsafe extern "C" fn xcalloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = calloc(size, 1 as size_t);
    if ptr.is_null() {
        fprintf(
            stderr,
            b"Out of memory!\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exit(EXIT_FAILURE);
    }
    return ptr;
}
unsafe extern "C" fn vspeak(
    mut msg: *const ::core::ffi::c_char,
    mut blank: bool,
    mut ap: ::core::ffi::VaList,
) {
    if msg.is_null() {
        return;
    }
    if strlen(msg) == 0 as size_t {
        return;
    }
    if blank as ::core::ffi::c_int == true_0 {
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    let mut msglen: ::core::ffi::c_int = strlen(msg) as ::core::ffi::c_int;
    let mut size: ssize_t = 2000 as ssize_t;
    let mut rendered: *mut ::core::ffi::c_char =
        xcalloc(size as size_t) as *mut ::core::ffi::c_char;
    let mut renderp: *mut ::core::ffi::c_char = rendered;
    let mut pluralize: bool = false_0 != 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < msglen {
        if *msg.offset(i as isize) as ::core::ffi::c_int != '%' as i32 {
            if strncmp(
                msg.offset(i as isize),
                b"floor\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            ) == 0 as ::core::ffi::c_int
                && !strchr(
                    b" .\0" as *const u8 as *const ::core::ffi::c_char,
                    *msg.offset((i + 5 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int,
                )
                .is_null()
                && !(!(tstbit(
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
                    || game.loc == LOC_BUILDING as ::core::ffi::c_int)
            {
                strcpy(
                    renderp,
                    b"ground\0" as *const u8 as *const ::core::ffi::c_char,
                );
                renderp = renderp.offset(6 as ::core::ffi::c_int as isize);
                i += 4 as ::core::ffi::c_int;
                size -= 5 as ssize_t;
            } else {
                let fresh0 = renderp;
                renderp = renderp.offset(1);
                *fresh0 = *msg.offset(i as isize);
                size -= 1;
            }
        } else {
            i += 1;
            if *msg.offset(i as isize) as ::core::ffi::c_int == 'd' as i32 {
                let mut arg: int32_t = ap.arg::<int32_t>();
                let mut ret: ::core::ffi::c_int = snprintf(
                    renderp,
                    size as size_t,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    arg,
                );
                if (ret as ssize_t) < size {
                    renderp = renderp.offset(ret as isize);
                    size -= ret as ssize_t;
                }
                pluralize = arg != 1 as int32_t;
            }
            if *msg.offset(i as isize) as ::core::ffi::c_int == 's' as i32 {
                let mut arg_0: *mut ::core::ffi::c_char = ap.arg::<*mut ::core::ffi::c_char>();
                strncat(renderp, arg_0, (size - 1 as ssize_t) as size_t);
                let mut len: size_t = strlen(renderp);
                renderp = renderp.offset(len as isize);
                size = (size as size_t).wrapping_sub(len) as ssize_t as ssize_t;
            }
            if *msg.offset(i as isize) as ::core::ffi::c_int == 'S' as i32 {
                if pluralize {
                    let fresh1 = renderp;
                    renderp = renderp.offset(1);
                    *fresh1 = 's' as i32 as ::core::ffi::c_char;
                    size -= 1;
                }
            }
            if *msg.offset(i as isize) as ::core::ffi::c_int == 'V' as i32 {
                strcpy(renderp, VERSION.as_ptr());
                let mut len_0: size_t = strlen(VERSION.as_ptr());
                renderp = renderp.offset(len_0 as isize);
                size = (size as size_t).wrapping_sub(len_0) as ssize_t as ssize_t;
            }
        }
        i += 1;
    }
    *renderp = 0 as ::core::ffi::c_char;
    printf(
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        rendered,
    );
    free(rendered as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn speak(mut msg: *const ::core::ffi::c_char, mut args: ...) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    vspeak(msg, true_0 != 0, ap.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn sspeak(msg: ::core::ffi::c_int, mut args: ...) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    fputc('\n' as i32, stdout);
    vprintf(
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char).offset(msg as isize),
        ap.as_va_list(),
    );
    fputc('\n' as i32, stdout);
}
#[no_mangle]
pub unsafe extern "C" fn pspeak(
    mut msg: vocab_t,
    mut mode: speaktype,
    mut blank: bool,
    mut skip: ::core::ffi::c_int,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    match mode as ::core::ffi::c_uint {
        0 => {
            vspeak(
                (*(&raw const objects as *const object_t).offset(msg as isize)).inventory,
                blank,
                ap.as_va_list(),
            );
        }
        1 => {
            vspeak(
                *(*(&raw const objects as *const object_t).offset(msg as isize))
                    .descriptions
                    .offset(skip as isize),
                blank,
                ap.as_va_list(),
            );
        }
        2 => {
            vspeak(
                *(*(&raw const objects as *const object_t).offset(msg as isize))
                    .sounds
                    .offset(skip as isize),
                blank,
                ap.as_va_list(),
            );
        }
        3 => {
            vspeak(
                *(*(&raw const objects as *const object_t).offset(msg as isize))
                    .texts
                    .offset(skip as isize),
                blank,
                ap.as_va_list(),
            );
        }
        4 => {
            vspeak(
                *(*(&raw const objects as *const object_t).offset(msg as isize))
                    .changes
                    .offset(skip as isize),
                blank,
                ap.as_va_list(),
            );
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn rspeak(mut i: vocab_t, mut args: ...) {
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    vspeak(
        *(&raw mut arbitrary_messages as *mut *const ::core::ffi::c_char).offset(i as isize),
        true_0 != 0,
        ap.as_va_list(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn echo_input(
    mut destination: *mut FILE,
    mut input_prompt: *const ::core::ffi::c_char,
    mut input: *const ::core::ffi::c_char,
) {
    let mut len: size_t = strlen(input_prompt)
        .wrapping_add(strlen(input))
        .wrapping_add(1 as size_t);
    let mut prompt_and_input: *mut ::core::ffi::c_char = xcalloc(len) as *mut ::core::ffi::c_char;
    strcpy(prompt_and_input, input_prompt);
    strcat(prompt_and_input, input);
    fprintf(
        destination,
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        prompt_and_input,
    );
    free(prompt_and_input as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn word_count(mut str: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut delims: [::core::ffi::c_char; 3] =
        ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b" \t\0");
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut inblanks: ::core::ffi::c_int = true_0;
    let mut s: *mut ::core::ffi::c_char = str;
    while *s != 0 {
        if inblanks != 0 {
            if strchr(
                &raw mut delims as *mut ::core::ffi::c_char,
                *s as ::core::ffi::c_int,
            )
            .is_null()
            {
                count += 1;
                inblanks = false_0;
            }
        } else if !strchr(
            &raw mut delims as *mut ::core::ffi::c_char,
            *s as ::core::ffi::c_int,
        )
        .is_null()
        {
            inblanks = true_0;
        }
        s = s.offset(1);
    }
    return count;
}
unsafe extern "C" fn get_input() -> *mut ::core::ffi::c_char {
    let mut input_prompt: [::core::ffi::c_char; 3] =
        ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"> \0");
    if !game.settings.prompt {
        input_prompt[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    loop {
        input = readline(&raw mut input_prompt as *mut ::core::ffi::c_char);
        if input.is_null() {
            return input;
        }
        if !(*input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32) {
            break;
        }
        free(input as *mut ::core::ffi::c_void);
    }
    *input.offset(strcspn(input, b"\n\0" as *const u8 as *const ::core::ffi::c_char) as isize) =
        0 as ::core::ffi::c_char;
    add_history(input);
    if isatty(0 as ::core::ffi::c_int) == 0 {
        echo_input(
            stdout,
            &raw mut input_prompt as *mut ::core::ffi::c_char,
            input,
        );
    }
    if let Some(logfp) = game.settings.logfp.as_mut() {
        use std::io::Write;
        let line = ::std::ffi::CStr::from_ptr(input).to_string_lossy();
        let _ = writeln!(logfp, "{}", line);
    }
    return input;
}
#[no_mangle]
pub unsafe extern "C" fn silent_yes() -> bool {
    let mut outcome: bool = false_0 != 0;
    loop {
        let mut reply: *mut ::core::ffi::c_char = get_input();
        if reply.is_null() {
            free(reply as *mut ::core::ffi::c_void);
            exit(EXIT_SUCCESS);
        }
        if strlen(reply) == 0 as size_t {
            free(reply as *mut ::core::ffi::c_void);
            rspeak(PLEASE_ANSWER as ::core::ffi::c_int as vocab_t);
        } else {
            let mut firstword: *mut ::core::ffi::c_char =
                xcalloc(strlen(reply).wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
            sscanf(
                reply,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
            );
            free(reply as *mut ::core::ffi::c_void);
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i < strlen(firstword) as ::core::ffi::c_int {
                *firstword.offset(i as isize) = ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int =
                                *firstword.offset(i as isize) as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_tolower_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = tolower(*firstword.offset(i as isize) as ::core::ffi::c_int);
                        }
                    } else {
                        __res = *(*__ctype_tolower_loc())
                            .offset(*firstword.offset(i as isize) as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }) as ::core::ffi::c_char;
                i += 1;
            }
            let mut yes_0: ::core::ffi::c_int = strncmp(
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut y: ::core::ffi::c_int = strncmp(
                b"y\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut no: ::core::ffi::c_int = strncmp(
                b"no\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut n: ::core::ffi::c_int = strncmp(
                b"n\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            free(firstword as *mut ::core::ffi::c_void);
            if yes_0 == 0 as ::core::ffi::c_int || y == 0 as ::core::ffi::c_int {
                outcome = true_0 != 0;
                break;
            } else if no == 0 as ::core::ffi::c_int || n == 0 as ::core::ffi::c_int {
                outcome = false_0 != 0;
                break;
            } else {
                rspeak(PLEASE_ANSWER as ::core::ffi::c_int as vocab_t);
            }
        }
    }
    return outcome;
}
#[no_mangle]
pub unsafe extern "C" fn yes(
    mut question: *const ::core::ffi::c_char,
    mut yes_response: *const ::core::ffi::c_char,
    mut no_response: *const ::core::ffi::c_char,
) -> bool {
    let mut outcome: bool = false_0 != 0;
    loop {
        speak(question);
        let mut reply: *mut ::core::ffi::c_char = get_input();
        if reply.is_null() {
            free(reply as *mut ::core::ffi::c_void);
            exit(EXIT_SUCCESS);
        }
        if strlen(reply) == 0 as size_t {
            free(reply as *mut ::core::ffi::c_void);
            rspeak(PLEASE_ANSWER as ::core::ffi::c_int as vocab_t);
        } else {
            let mut firstword: *mut ::core::ffi::c_char =
                xcalloc(strlen(reply).wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
            sscanf(
                reply,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
            );
            free(reply as *mut ::core::ffi::c_void);
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i < strlen(firstword) as ::core::ffi::c_int {
                *firstword.offset(i as isize) = ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int =
                                *firstword.offset(i as isize) as ::core::ffi::c_int;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_tolower_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = tolower(*firstword.offset(i as isize) as ::core::ffi::c_int);
                        }
                    } else {
                        __res = *(*__ctype_tolower_loc())
                            .offset(*firstword.offset(i as isize) as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int;
                    }
                    __res
                }) as ::core::ffi::c_char;
                i += 1;
            }
            let mut yes_0: ::core::ffi::c_int = strncmp(
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut y: ::core::ffi::c_int = strncmp(
                b"y\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut no: ::core::ffi::c_int = strncmp(
                b"no\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            let mut n: ::core::ffi::c_int = strncmp(
                b"n\0" as *const u8 as *const ::core::ffi::c_char,
                firstword,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            free(firstword as *mut ::core::ffi::c_void);
            if yes_0 == 0 as ::core::ffi::c_int || y == 0 as ::core::ffi::c_int {
                speak(yes_response);
                outcome = true_0 != 0;
                break;
            } else if no == 0 as ::core::ffi::c_int || n == 0 as ::core::ffi::c_int {
                speak(no_response);
                outcome = false_0 != 0;
                break;
            } else {
                rspeak(PLEASE_ANSWER as ::core::ffi::c_int as vocab_t);
            }
        }
    }
    return outcome;
}
unsafe extern "C" fn get_motion_vocab_id(
    mut word: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < NMOTIONS {
        let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while j
            < (*(&raw const motions as *const motion_t).offset(i as isize))
                .words
                .n
        {
            if strncasecmp(
                word,
                *(*(&raw const motions as *const motion_t).offset(i as isize))
                    .words
                    .strs
                    .offset(j as isize),
                TOKLEN as size_t,
            ) == 0 as ::core::ffi::c_int
                && (strlen(word) > 1 as size_t
                    || strchr(
                        ignore,
                        *word.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    )
                    .is_null()
                    || !game.settings.oldstyle)
            {
                return i;
            }
            j += 1;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn get_object_vocab_id(
    mut word: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < NOBJECTS + 1 as ::core::ffi::c_int {
        let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while j
            < (*(&raw const objects as *const object_t).offset(i as isize))
                .words
                .n
        {
            if strncasecmp(
                word,
                *(*(&raw const objects as *const object_t).offset(i as isize))
                    .words
                    .strs
                    .offset(j as isize),
                TOKLEN as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                return i;
            }
            j += 1;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn get_action_vocab_id(
    mut word: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < NACTIONS {
        let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while j
            < (*(&raw const actions as *const action_t).offset(i as isize))
                .words
                .n
        {
            if strncasecmp(
                word,
                *(*(&raw const actions as *const action_t).offset(i as isize))
                    .words
                    .strs
                    .offset(j as isize),
                TOKLEN as size_t,
            ) == 0 as ::core::ffi::c_int
                && (strlen(word) > 1 as size_t
                    || strchr(
                        ignore,
                        *word.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    )
                    .is_null()
                    || !game.settings.oldstyle)
            {
                return i;
            }
            j += 1;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn is_valid_int(mut str: *const ::core::ffi::c_char) -> bool {
    if *str as ::core::ffi::c_int == '-' as i32 {
        str = str.offset(1);
    }
    if *str == 0 {
        return false_0 != 0;
    }
    while *str != 0 {
        if *(*__ctype_b_loc()).offset(*str as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
        {
            return false_0 != 0;
        } else {
            str = str.offset(1);
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn get_vocab_metadata(
    mut word: *const ::core::ffi::c_char,
    mut id: *mut vocab_t,
    mut type_0: *mut word_type_t,
) {
    if strncmp(
        word,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        *id = WORD_EMPTY as vocab_t;
        *type_0 = NO_WORD_TYPE;
        return;
    }
    let mut ref_num: vocab_t = 0;
    ref_num = get_motion_vocab_id(word) as vocab_t;
    if ref_num != WORD_NOT_FOUND {
        *id = ref_num;
        *type_0 = MOTION;
        return;
    }
    ref_num = get_object_vocab_id(word) as vocab_t;
    if ref_num != WORD_NOT_FOUND {
        *id = ref_num;
        *type_0 = OBJECT;
        return;
    }
    ref_num = get_action_vocab_id(word) as vocab_t;
    if ref_num != WORD_NOT_FOUND {
        *id = ref_num;
        *type_0 = ACTION;
        return;
    }
    if strcasecmp(word, &raw mut game.zzword as *mut ::core::ffi::c_char) == 0 as ::core::ffi::c_int
    {
        *id = PART as ::core::ffi::c_int as vocab_t;
        *type_0 = ACTION;
        return;
    }
    if is_valid_int(word) {
        *id = WORD_EMPTY as vocab_t;
        *type_0 = NUMERIC;
        return;
    }
    *id = WORD_NOT_FOUND as vocab_t;
    *type_0 = NO_WORD_TYPE;
}
unsafe extern "C" fn tokenize(mut raw: *mut ::core::ffi::c_char, mut cmd: *mut command_t) {
    memset(
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(0 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
    );
    memset(
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
    );
    sscanf(
        raw,
        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(0 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_char,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_char,
    );
    if game.settings.oldstyle {
        (*cmd).word[1 as ::core::ffi::c_int as usize].raw[(TOKLEN + TOKLEN) as usize] =
            '\0' as i32 as ::core::ffi::c_char;
        (*cmd).word[0 as ::core::ffi::c_int as usize].raw[(TOKLEN + TOKLEN) as usize] =
            (*cmd).word[1 as ::core::ffi::c_int as usize].raw[(TOKLEN + TOKLEN) as usize];
        let mut i: size_t = 0 as size_t;
        while i < strlen(
            &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
                .offset(0 as ::core::ffi::c_int as isize))
            .raw as *mut ::core::ffi::c_char,
        ) {
            (*cmd).word[0 as ::core::ffi::c_int as usize].raw[i as usize] = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int =
                            (*cmd).word[0 as ::core::ffi::c_int as usize].raw[i as usize]
                                as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(
                            (*cmd).word[0 as ::core::ffi::c_int as usize].raw[i as usize]
                                as ::core::ffi::c_int,
                        );
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(
                        (*cmd).word[0 as ::core::ffi::c_int as usize].raw[i as usize]
                            as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
                }
                __res
            })
                as ::core::ffi::c_char;
            i = i.wrapping_add(1);
        }
        let mut i_0: size_t = 0 as size_t;
        while i_0
            < strlen(
                &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
                    .offset(1 as ::core::ffi::c_int as isize))
                .raw as *mut ::core::ffi::c_char,
            )
        {
            (*cmd).word[1 as ::core::ffi::c_int as usize].raw[i_0 as usize] = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int =
                            (*cmd).word[1 as ::core::ffi::c_int as usize].raw[i_0 as usize]
                                as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(
                            (*cmd).word[1 as ::core::ffi::c_int as usize].raw[i_0 as usize]
                                as ::core::ffi::c_int,
                        );
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(
                        (*cmd).word[1 as ::core::ffi::c_int as usize].raw[i_0 as usize]
                            as ::core::ffi::c_int as isize,
                    ) as ::core::ffi::c_int;
                }
                __res
            })
                as ::core::ffi::c_char;
            i_0 = i_0.wrapping_add(1);
        }
    }
    get_vocab_metadata(
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(0 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_char,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(0 as ::core::ffi::c_int as isize))
        .id,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(0 as ::core::ffi::c_int as isize))
        .type_0,
    );
    get_vocab_metadata(
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .raw as *mut ::core::ffi::c_char,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .id,
        &raw mut (*(&raw mut (*cmd).word as *mut command_word_t)
            .offset(1 as ::core::ffi::c_int as isize))
        .type_0,
    );
    (*cmd).state = TOKENIZED;
}
#[no_mangle]
pub unsafe extern "C" fn get_command_input(mut command: *mut command_t) -> bool {
    let mut inputbuf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    loop {
        input = get_input();
        if input.is_null() {
            return false_0 != 0;
        }
        if word_count(input) > 2 as ::core::ffi::c_int {
            rspeak(TWO_WORDS as ::core::ffi::c_int as vocab_t);
            free(input as *mut ::core::ffi::c_void);
        } else {
            if strcmp(input, b"\0" as *const u8 as *const ::core::ffi::c_char)
                != 0 as ::core::ffi::c_int
            {
                break;
            }
            free(input as *mut ::core::ffi::c_void);
        }
    }
    strncpy(
        &raw mut inputbuf as *mut ::core::ffi::c_char,
        input,
        (LINESIZE - 1 as ::core::ffi::c_int) as size_t,
    );
    free(input as *mut ::core::ffi::c_void);
    tokenize(&raw mut inputbuf as *mut ::core::ffi::c_char, command);
    (*command).state = GIVEN;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn clear_command(mut cmd: *mut command_t) {
    (*cmd).verb = ACT_NULL as ::core::ffi::c_int as verb_t;
    (*cmd).part = unknown;
    game.oldobj = (*cmd).obj;
    (*cmd).obj = NO_OBJECT as ::core::ffi::c_int as obj_t;
    (*cmd).state = EMPTY;
}
#[no_mangle]
pub unsafe extern "C" fn juggle(mut object: obj_t) {
    let mut i: loc_t = 0;
    let mut j: loc_t = 0;
    i = game.place[object as usize];
    j = game.fixed[object as usize];
    move_0(object, i);
    move_0(object + NOBJECTS, j);
}
#[export_name = "move"]
pub unsafe extern "C" fn move_0(mut object: obj_t, mut where_0: loc_t) {
    let mut from: loc_t = 0;
    if object > NOBJECTS {
        from = game.fixed[(object as ::core::ffi::c_int - NOBJECTS) as usize];
    } else {
        from = game.place[object as usize];
    }
    if from != LOC_NOWHERE as ::core::ffi::c_int && from != CARRIED {
        carry(object, from);
    }
    drop(&mut game, object, where_0);
}
#[no_mangle]
pub unsafe extern "C" fn put(
    mut object: obj_t,
    mut where_0: loc_t,
    mut pval: ::core::ffi::c_int,
) -> loc_t {
    move_0(object, where_0);
    return -(1 as loc_t) - game.prop[pval as usize];
}
#[no_mangle]
pub unsafe extern "C" fn carry(mut object: obj_t, mut where_0: loc_t) {
    let mut temp: ::core::ffi::c_int = 0;
    if object <= NOBJECTS {
        if game.place[object as usize] == CARRIED {
            return;
        }
        game.place[object as usize] = CARRIED as loc_t;
        if object != BIRD as ::core::ffi::c_int {
            game.holdng += 1;
        }
    }
    if game.atloc[where_0 as usize] == object {
        game.atloc[where_0 as usize] = game.link[object as usize] as ::core::ffi::c_int;
        return;
    }
    temp = game.atloc[where_0 as usize];
    while game.link[temp as usize] != object {
        temp = game.link[temp as usize] as ::core::ffi::c_int;
    }
    game.link[temp as usize] = game.link[object as usize];
}
#[no_mangle]
pub unsafe extern "C" fn atdwrf(mut where_0: loc_t) -> ::core::ffi::c_int {
    let mut at: ::core::ffi::c_int = 0;
    at = 0 as ::core::ffi::c_int;
    if game.dflag < 2 as ::core::ffi::c_int {
        return at;
    }
    at = -(1 as ::core::ffi::c_int);
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i <= NDWARVES - 1 as ::core::ffi::c_int {
        if game.dloc[i as usize] == where_0 {
            return i;
        }
        if game.dloc[i as usize] != 0 as ::core::ffi::c_int {
            at = 0 as ::core::ffi::c_int;
        }
        i += 1;
    }
    return at;
}
#[no_mangle]
pub unsafe extern "C" fn setbit(mut bit: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((1 as ::core::ffi::c_long) << bit) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn tstbit(mut mask: ::core::ffi::c_int, mut bit: ::core::ffi::c_int) -> bool {
    return mask & (1 as ::core::ffi::c_int) << bit != 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bug(mut num: bugtype, mut error_string: *const ::core::ffi::c_char) -> ! {
    fprintf(
        stderr,
        b"Fatal error %d, %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
        num as ::core::ffi::c_uint,
        error_string,
    );
    exit(EXIT_FAILURE);
}
#[no_mangle]
pub unsafe extern "C" fn state_change(mut obj: obj_t, mut state: ::core::ffi::c_int) {
    game.prop[obj as usize] = state;
    pspeak(obj as vocab_t, change, true_0 != 0, state);
}
pub const VERSION: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"1.9\0") };

/// TRANSITIONAL: read one line through libedit, the same way the unconverted
/// input code does, so that both share one input stream. Replaced with a
/// std-based reader when the rest of this module is converted.
pub fn read_line_libedit(prompt: &str) -> Option<String> {
    let prompt = ::std::ffi::CString::new(prompt).expect("prompt has no NUL");
    // SAFETY: readline returns NULL or a malloc'd NUL-terminated string,
    // which we copy and then free.
    unsafe {
        let line = readline(prompt.as_ptr());
        if line.is_null() {
            return None;
        }
        let text = ::std::ffi::CStr::from_ptr(line).to_string_lossy().into_owned();
        free(line as *mut ::core::ffi::c_void);
        Some(text)
    }
}

/// TRANSITIONAL: the parts of this module already converted to safe Rust.
/// They live in their own module so the `game` static imported above is not
/// in scope here.
pub mod converted {
    use std::fmt::Write as _;
    use std::io::{IsTerminal, Write as _};

    use crate::src::advent::*;
    use crate::src::dungeon_bridge::*;

    /// A value substituted for a `%d` or `%s` specifier in a message.
    #[derive(Debug, Clone, Copy)]
    pub enum Arg<'a> {
        Int(i32),
        Str(&'a str),
    }

    impl From<i32> for Arg<'_> {
        fn from(n: i32) -> Self {
            Arg::Int(n)
        }
    }

    impl<'a> From<&'a str> for Arg<'a> {
        fn from(s: &'a str) -> Self {
            Arg::Str(s)
        }
    }

    /// Expand a message template. `%d` and `%s` take the next argument, `%S`
    /// becomes "s" unless the previous number was 1, and `%V` is the program
    /// version. "floor" becomes "ground" when the player is outdoors.
    fn render(game: &Game, msg: &str, args: &[Arg]) -> String {
        let bytes = msg.as_bytes();
        let mut args = args.iter();
        let mut out = String::with_capacity(msg.len());
        let mut pluralize = false;
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'%' {
                // Least obtrusive way to deal with artifacts "on the floor"
                // being dropped outside of both cave and building.
                if msg[i..].starts_with("floor")
                    && matches!(bytes.get(i + 5), None | Some(b' ' | b'.'))
                    && !inside(game.loc)
                {
                    out.push_str("ground");
                    i += 5;
                } else {
                    out.push(char::from(bytes[i]));
                    i += 1;
                }
                continue;
            }
            match bytes.get(i + 1) {
                Some(b'd') => match args.next() {
                    Some(&Arg::Int(n)) => {
                        write!(out, "{n}").unwrap();
                        pluralize = n != 1;
                    }
                    other => panic!("%d in {msg:?} needs a number, got {other:?}"),
                },
                Some(b's') => match args.next() {
                    Some(&Arg::Str(s)) => out.push_str(s),
                    other => panic!("%s in {msg:?} needs a string, got {other:?}"),
                },
                Some(b'S') if pluralize => out.push('s'),
                Some(b'V') => out.push_str(VERSION),
                _ => {}
            }
            i += 2;
        }
        out
    }

    fn vspeak(game: &Game, msg: Option<&str>, blank: bool, args: &[Arg]) {
        let Some(msg) = msg.filter(|m| !m.is_empty()) else {
            return;
        };
        if blank {
            println!();
        }
        println!("{}", render(game, msg, args));
    }

    /// Print a message preceded by a blank line. Does nothing for a missing
    /// or empty message.
    pub fn speak(game: &Game, msg: Option<&str>) {
        vspeak(game, msg, true, &[]);
    }

    /// Like `speak`, filling the message's specifiers from `args`.
    pub fn speak_with(game: &Game, msg: Option<&str>, args: &[Arg]) {
        vspeak(game, msg, true, args);
    }

    /// Read a line of input, skipping comment lines that start with '#'.
    /// Echoes the line when input is not a terminal (so transcripts read
    /// properly) and copies it to the log file if there is one. Returns None
    /// at end of input.
    pub fn get_input(game: &mut Game) -> Option<String> {
        let prompt = if game.settings.prompt { "> " } else { "" };

        // Print a blank line.
        println!();

        let mut input = loop {
            let line = super::read_line_libedit(prompt)?;
            if !line.starts_with('#') {
                break line;
            }
        };

        if let Some(end) = input.find('\n') {
            input.truncate(end);
        }

        if !std::io::stdin().is_terminal() {
            println!("{prompt}{input}");
        }
        if let Some(logfp) = game.settings.logfp.as_mut() {
            let _ = writeln!(logfp, "{input}");
        }

        Some(input)
    }

    /// Print `question` and wait for a yes/no answer. If yes, print
    /// `yes_response` and return true; if no, print `no_response` and return
    /// false. Any answer starting with "y" or "n" counts.
    pub fn yes(
        game: &mut Game,
        question: Option<&str>,
        yes_response: Option<&str>,
        no_response: Option<&str>,
    ) -> bool {
        loop {
            speak(game, question);

            // Should be unreachable: input should never run out here.
            let Some(reply) = get_input(game) else {
                exit(0);
            };
            if reply.is_empty() {
                rspeak(game, PLEASE_ANSWER);
                continue;
            }

            let first_word = reply
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if first_word.starts_with('y') {
                speak(game, yes_response);
                return true;
            } else if first_word.starts_with('n') {
                speak(game, no_response);
                return false;
            }
            rspeak(game, PLEASE_ANSWER);
        }
    }

    /// Print the i-th "random" message (section 6 of the database).
    pub fn rspeak(game: &Game, i: Vocab) {
        vspeak(game, ARBITRARY_MESSAGES[i as usize], true, &[]);
    }

    /// Like `rspeak`, filling the message's specifiers from `args`.
    pub fn rspeak_with(game: &Game, i: Vocab, args: &[Arg]) {
        vspeak(game, ARBITRARY_MESSAGES[i as usize], true, args);
    }

    /// Place an object at a given location, prefixing it onto the game.atloc
    /// list. Decrement game.holdng if the object was being toted.
    pub fn drop(game: &mut Game, object: Obj, where_: Loc) {
        if object > NOBJECTS {
            game.fixed[(object - NOBJECTS) as usize] = where_;
        } else {
            // The bird has to be weightless. This ugly hack (and the
            // corresponding code in carry) brought to you by the fact that when
            // the bird is caged, we need to be able to either 'take bird' or
            // 'take cage' and have the right thing happen.
            if game.place[object as usize] == CARRIED && object != BIRD {
                game.holdng -= 1;
            }
            game.place[object as usize] = where_;
        }
        if where_ == LOC_NOWHERE || where_ == CARRIED {
            return;
        }
        game.link[object as usize] = game.atloc[where_ as usize];
        game.atloc[where_ as usize] = object;
    }

    /// Set the LCG seed, then generate the Z'ZZZ word from it.
    pub fn set_seed(game: &mut Game, seedval: i32) {
        game.lcg_x = (i64::from(seedval) % LCG_M) as i32;
        if game.lcg_x < 0 {
            game.lcg_x += LCG_M as i32;
        }
        for i in 0..TOKLEN {
            game.zzword[i] = (b'A' + randrange(game, 26) as u8) as std::ffi::c_char;
        }
        // Force the second character to an apostrophe.
        game.zzword[1] = b'\'' as std::ffi::c_char;
        game.zzword[TOKLEN] = 0;
    }

    /// Return the LCG's current value, and then iterate it.
    fn get_next_lcg_value(game: &mut Game) -> i32 {
        let old_x = game.lcg_x;
        game.lcg_x = ((LCG_A * i64::from(game.lcg_x) + LCG_C) % LCG_M) as i32;
        old_x
    }

    /// Return a random integer from [0, range).
    pub fn randrange(game: &mut Game, range: i32) -> i32 {
        (i64::from(range) * i64::from(get_next_lcg_value(game)) / LCG_M) as i32
    }
}
pub use converted::{drop, randrange, set_seed};
