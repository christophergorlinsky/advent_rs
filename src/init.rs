use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn rand() -> ::core::ffi::c_int;
    fn srand(__seed: ::core::ffi::c_uint);
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    static locations: [location_t; 0];
    static objects: [object_t; 0];
    static mut conditions: [::core::ffi::c_long; 0];
    static travel: [travelop_t; 0];
    static tkey: [::core::ffi::c_long; 0];
    #[link_name = "drop"]
    fn drop_0(_: obj_t, _: loc_t);
    fn setbit(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn set_seed(_: int32_t);
}
pub type __int32_t = i32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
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
pub type scorebonus = ::core::ffi::c_uint;
pub const victory: scorebonus = 3;
pub const defeat: scorebonus = 2;
pub const splatter: scorebonus = 1;
pub const none: scorebonus = 0;
pub type score_t = scorebonus;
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
pub struct settings_t {
    pub logfp: *mut FILE,
    pub oldstyle: bool,
    pub prompt: bool,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const COND_FORCED: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NLOCATIONS: ::core::ffi::c_int = 184 as ::core::ffi::c_int;
pub const NOBJECTS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const GAMELIMIT: ::core::ffi::c_int = 330 as ::core::ffi::c_int;
pub const WARNTIME: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const FLASHTIME: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const WORD_EMPTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STATE_NOTFOUND: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut settings: settings_t = settings_t {
    logfp: ::core::ptr::null::<FILE>() as *mut FILE,
    oldstyle: false_0 != 0,
    prompt: true_0 != 0,
};
#[no_mangle]
pub static mut game: game_t = game_t {
    lcg_x: 0,
    abbnum: 5 as ::core::ffi::c_int,
    bonus: none,
    chloc: LOC_DEADEND12 as ::core::ffi::c_int as loc_t,
    chloc2: LOC_DEADEND13 as ::core::ffi::c_int as loc_t,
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
    knfloc: 0,
    limit: GAMELIMIT,
    loc: LOC_START as ::core::ffi::c_int as loc_t,
    newloc: LOC_START as ::core::ffi::c_int as loc_t,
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
    dloc: [
        0,
        LOC_KINGHALL as ::core::ffi::c_int,
        LOC_WESTBANK as ::core::ffi::c_int,
        LOC_Y2 as ::core::ffi::c_int,
        LOC_ALIKE3 as ::core::ffi::c_int,
        LOC_COMPLEX as ::core::ffi::c_int,
        LOC_DEADEND12 as ::core::ffi::c_int,
    ],
    odloc: [0; 7],
    fixed: [0; 70],
    link: [0; 139],
    place: [0; 70],
    hinted: [0; 10],
    hintlc: [0; 10],
    prop: [0; 70],
};
#[no_mangle]
pub unsafe extern "C" fn initialise() -> ::core::ffi::c_int {
    if settings.oldstyle {
        printf(b"Initialising...\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    srand(time(::core::ptr::null_mut::<time_t>()) as ::core::ffi::c_uint);
    let mut seedval: ::core::ffi::c_int = rand();
    set_seed(seedval as int32_t);
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i <= NOBJECTS {
        game.place[i as usize] = LOC_NOWHERE as ::core::ffi::c_int as loc_t;
        i += 1;
    }
    let mut i_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i_0 <= NLOCATIONS {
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
                *(&raw mut conditions as *mut ::core::ffi::c_long).offset(i_0 as isize) |=
                    ((1 as ::core::ffi::c_int) << COND_FORCED) as ::core::ffi::c_long;
            }
        }
        i_0 += 1;
    }
    let mut i_1: ::core::ffi::c_int = NOBJECTS;
    while i_1 >= 1 as ::core::ffi::c_int {
        if (*(&raw const objects as *const object_t).offset(i_1 as isize)).fixd
            > 0 as ::core::ffi::c_int
        {
            drop_0(
                i_1 as obj_t + NOBJECTS,
                (*(&raw const objects as *const object_t).offset(i_1 as isize)).fixd as loc_t,
            );
            drop_0(
                i_1 as obj_t,
                (*(&raw const objects as *const object_t).offset(i_1 as isize)).plac as loc_t,
            );
        }
        i_1 -= 1;
    }
    let mut i_2: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i_2 <= NOBJECTS {
        let mut k_0: ::core::ffi::c_int = NOBJECTS + 1 as ::core::ffi::c_int - i_2;
        game.fixed[k_0 as usize] =
            (*(&raw const objects as *const object_t).offset(k_0 as isize)).fixd as loc_t;
        if (*(&raw const objects as *const object_t).offset(k_0 as isize)).plac
            != 0 as ::core::ffi::c_int
            && (*(&raw const objects as *const object_t).offset(k_0 as isize)).fixd
                <= 0 as ::core::ffi::c_int
        {
            drop_0(
                k_0 as obj_t,
                (*(&raw const objects as *const object_t).offset(k_0 as isize)).plac as loc_t,
            );
        }
        i_2 += 1;
    }
    let mut treasure: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while treasure <= NOBJECTS {
        if (*(&raw const objects as *const object_t).offset(treasure as isize)).is_treasure {
            if !(*(&raw const objects as *const object_t).offset(treasure as isize))
                .inventory
                .is_null()
            {
                game.prop[treasure as usize] = STATE_NOTFOUND;
            }
            game.tally = game.tally - game.prop[treasure as usize];
        }
        treasure += 1;
    }
    game.conds = setbit(11 as ::core::ffi::c_int);
    return seedval;
}
