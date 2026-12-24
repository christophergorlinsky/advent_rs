//! Saving and resuming.
//!
//! (ESR) This replaces a bunch of particularly nasty FORTRAN-derived code;
//! see the history.adoc file in the source distribution for discussion.
//!
//! A save file is the C version's `struct save_t` written out in native
//! (x86-64) layout, so saves are interchangeable between the two programs:
//!
//! | Offset | Contents                                           |
//! |-------:|----------------------------------------------------|
//! | 0      | `savetime`: i64 seconds since the epoch            |
//! | 8      | `mode`: i32, always -1; for version detection only |
//! | 12     | `version`: i32                                     |
//! | 16     | the `Game` fields, see `write_game`                |

use std::fs::File;
use std::io::{self, Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use super::advent::*;
use super::dungeon::*;
use super::misc::{print_line, read_line, rspeak, rspeak_with, yes};

/// Bump on save format change.
///
/// Note: Verify that the tests run clean before bumping this, then rebuild
/// the check files afterwards. Otherwise you will get a spurious failure due
/// to the old version having been generated into a check file.
pub const VRSION: i32 = 29;

/// Size in bytes of a save file.
const SAVE_SIZE: usize = 3192;

/// No counter in a genuine save file gets anywhere near this.
const MAX_COUNT: i32 = 1_000_000;

/// The `mode` field of every save file.
const SAVE_MODE: i32 = -1;

/// Write the game to `out` as a save file. No input or output from the
/// user. A `version` of None means the current version.
pub fn savefile(game: &Game, out: &mut impl Write, version: Option<i32>) -> io::Result<()> {
    let savetime = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);

    let mut w = Writer(Vec::with_capacity(SAVE_SIZE));
    w.i64(savetime);
    w.i32(SAVE_MODE);
    w.i32(version.unwrap_or(VRSION));
    write_game(&mut w, game);
    debug_assert_eq!(w.0.len(), SAVE_SIZE);
    out.write_all(&w.0)
}

/// Suspend. Offer to save things in a file, but charging some points (so
/// the player can't win by using saved games to retry battles or to start
/// over after learning zzword).
pub fn suspend(game: &mut Game) -> PhaseCode {
    rspeak(game, SUSPEND_WARNING);
    if !is_acceptable(game) {
        return PhaseCode::ClearObj;
    }
    game.saved += 5;

    let Some(mut file) = prompt_for_file(|name| File::create(name)) else {
        return PhaseCode::Top;
    };

    // As in the original, a failed write goes unreported.
    let _ = savefile(game, &mut file, None);
    drop(file);
    rspeak(game, RESUME_HELP);
    exit(0)
}

/// Resume. Read a suspended game back from a file.
pub fn resume(game: &mut Game) -> PhaseCode {
    if game.loc != LOC_START || game.abbrev[LOC_START as usize] != 1 {
        rspeak(game, RESUME_ABANDON);
        if !is_acceptable(game) {
            return PhaseCode::ClearObj;
        }
    }

    let Some(file) = prompt_for_file(|name| File::open(name)) else {
        return PhaseCode::Top;
    };
    restore(game, file)
}

/// Ask whether the player accepts the consequences just described.
fn is_acceptable(game: &mut Game) -> bool {
    yes(
        game,
        ARBITRARY_MESSAGES[THIS_ACCEPTABLE as usize],
        ARBITRARY_MESSAGES[OK_MAN as usize],
        ARBITRARY_MESSAGES[OK_MAN as usize],
    )
}

/// Prompt for a file name until `open` succeeds on it. None if input runs
/// out first.
fn prompt_for_file(open: impl Fn(&str) -> io::Result<File>) -> Option<File> {
    loop {
        let name = read_line("\nFile name: ")?;
        match open(&name) {
            Ok(file) => return Some(file),
            Err(_) => print_line(&format!("Can't open file {name}, try again.")),
        }
    }
}

/// Read and restore game state from a save file, assuming sane initial
/// state. A save from another version, or one whose contents are not
/// valid, leaves the game unchanged.
pub fn restore(game: &mut Game, mut input: impl Read) -> PhaseCode {
    // A short file reads as if padded with zeroes; it will fail validation.
    let mut buf = Vec::with_capacity(SAVE_SIZE);
    let _ = input.by_ref().take(SAVE_SIZE as u64).read_to_end(&mut buf);
    buf.resize(SAVE_SIZE, 0);

    let mut r = Reader { buf: &buf, pos: 0 };
    let _savetime = r.i64();
    let _mode = r.i32();
    let version = r.i32();

    if version != VRSION {
        rspeak_with(
            game,
            VERSION_SKEW,
            &[
                (version / 10).into(),
                (version % 10).into(),
                (VRSION / 10).into(),
                (VRSION % 10).into(),
            ],
        );
    } else if let Some(saved) = read_game(&mut r).filter(is_valid) {
        let settings = std::mem::take(&mut game.settings);
        *game = saved;
        // Keep the random number generator in range.
        game.lcg_x = i64::from(game.lcg_x).rem_euclid(LCG_M) as i32;
        game.settings = settings;
    }
    PhaseCode::Top
}

/// Check that a restored game's state is valid: that no values are outside
/// their minimum or maximum. (Save files can be roughly grouped into three
/// groups: valid and reachable state, valid but unreachable state, and
/// invalid state. Only the last is rejected.)
pub fn is_valid(valgame: &Game) -> bool {
    // Prevent division by zero.
    if valgame.abbnum == 0 {
        return false;
    }

    // Bounds check for locations.
    let loc_ok = |loc: Loc, min: Loc| (min..=NLOCATIONS).contains(&loc);
    if !loc_ok(valgame.chloc, -1)
        || !loc_ok(valgame.chloc2, -1)
        || !loc_ok(valgame.loc, 0)
        || !loc_ok(valgame.newloc, 0)
        || !loc_ok(valgame.oldloc, 0)
        || !loc_ok(valgame.oldlc2, 0)
    {
        return false;
    }

    // Bounds check for location arrays.
    let locs_ok = |locs: &[Loc]| locs.iter().all(|&loc| loc_ok(loc, -1));
    if !locs_ok(&valgame.dloc)
        || !locs_ok(&valgame.odloc)
        || !locs_ok(&valgame.place)
        || !locs_ok(&valgame.fixed)
    {
        return false;
    }

    // Bounds check for counters, so that they can't overflow. (The lamp
    // limit is left out: the "waste" command can legitimately make it huge.)
    let counts = [
        valgame.abbnum,
        valgame.clock1,
        valgame.clock2,
        valgame.detail,
        valgame.dflag,
        valgame.holdng,
        valgame.igo,
        valgame.iwest,
        valgame.numdie,
        valgame.saved,
        valgame.trnluz,
        valgame.turns,
    ];
    if !counts
        .iter()
        .chain(&valgame.abbrev)
        .chain(&valgame.hintlc)
        .all(|count| (-MAX_COUNT..=MAX_COUNT).contains(count))
    {
        return false;
    }

    // Bounds check for dwarves.
    let dwarves = 0..=NDWARVES as i32;
    if !dwarves.contains(&valgame.dtotal) || !dwarves.contains(&valgame.dkill) {
        return false;
    }

    // Validate that we didn't die too many times in save.
    if valgame.numdie >= NDEATHS {
        return false;
    }

    // Recalculate tally, throw the towel if in disagreement.
    let unfound = OBJECTS
        .iter()
        .zip(&valgame.prop)
        .skip(1)
        .filter(|&(object, &prop)| object.is_treasure && prop == STATE_NOTFOUND)
        .count();
    if unfound as i32 != valgame.tally {
        return false;
    }

    // Check that properties of objects aren't beyond expected.
    let bear_tamed = matches!(valgame.prop[BEAR as usize], CONTENTED_BEAR | BEAR_DEAD);
    for (obj, &prop) in valgame.prop.iter().enumerate() {
        if (STATE_NOTFOUND..=1).contains(&prop) {
            continue;
        }
        let obj = obj as Obj;
        // There are multiple different states for these, but it's
        // convenient to clump them together.
        let multistate = matches!(
            obj,
            RUG | DRAGON | BIRD | BOTTLE | PLANT | PLANT2 | TROLL | URN | EGGS | VASE | CHAIN
        );
        // As in the original, any of these objects is also accepted
        // whenever the bear is contented or dead.
        let ok = (multistate && prop == 2) || ((multistate || obj == BEAR) && bear_tamed);
        if !ok {
            return false;
        }
    }

    // Check that values in linked lists for objects in locations are inside
    // bounds.
    let objs_ok = |objs: &[Obj]| {
        objs.iter()
            .all(|obj| (NO_OBJECT..=NOBJECTS * 2).contains(obj))
    };
    objs_ok(&valgame.atloc) && objs_ok(&valgame.link) && chains_ok(valgame)
}

/// Check that every object listed at a location is recorded as being there.
/// This also means that the lists can't loop.
fn chains_ok(game: &Game) -> bool {
    let mut listed = [false; NOBJECTS as usize * 2 + 1];
    for (loc, &first) in game.atloc.iter().enumerate() {
        let mut obj = first;
        while obj != NO_OBJECT {
            let home = if obj > NOBJECTS {
                game.fixed[(obj - NOBJECTS) as usize]
            } else {
                game.place[obj as usize]
            };
            if home != loc as Loc || listed[obj as usize] {
                return false;
            }
            listed[obj as usize] = true;
            obj = game.link[obj as usize];
        }
    }
    true
}

/// Appends values in the save file's (little-endian) encoding.
struct Writer(Vec<u8>);

impl Writer {
    fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    fn i64(&mut self, v: i64) {
        self.bytes(&v.to_le_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }

    fn bool(&mut self, b: bool) {
        self.0.push(u8::from(b));
    }

    fn i32s(&mut self, vs: &[i32]) {
        vs.iter().for_each(|&v| self.i32(v));
    }

    /// Booleans stored as C ints.
    fn bools_as_i32s(&mut self, bs: &[bool]) {
        bs.iter().for_each(|&b| self.i32(i32::from(b)));
    }
}

/// Reads values in the save file's encoding.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let bytes = self.buf[self.pos..self.pos + N].try_into().unwrap();
        self.pos += N;
        bytes
    }

    fn i64(&mut self) -> i64 {
        i64::from_le_bytes(self.bytes())
    }

    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.bytes())
    }

    fn bool(&mut self) -> bool {
        self.bytes::<1>()[0] != 0
    }

    fn i32s(&mut self, vs: &mut [i32]) {
        vs.iter_mut().for_each(|v| *v = self.i32());
    }

    /// Booleans stored as C ints.
    fn bools_from_i32s(&mut self, bs: &mut [bool]) {
        bs.iter_mut().for_each(|b| *b = self.i32() != 0);
    }
}

/// Write the saved fields of `game`, in the order and layout of the C
/// `struct game_t`. Keep in step with `read_game`.
fn write_game(w: &mut Writer, game: &Game) {
    w.i32(game.lcg_x);
    w.i32(game.abbnum);
    w.i32(game.bonus as i32);
    w.i32(game.chloc);
    w.i32(game.chloc2);
    w.i32(game.clock1);
    w.i32(game.clock2);
    w.bool(game.clshnt);
    w.bool(game.closed);
    w.bool(game.closng);
    w.bool(game.lmwarn);
    w.bool(game.novice);
    w.bool(game.panic);
    w.bool(game.wzdark);
    w.bool(game.blooded);
    w.i32(game.conds);
    w.i32(game.detail);
    w.i32(game.dflag);
    w.i32(game.dkill);
    w.i32(game.dtotal);
    w.i32(game.foobar);
    w.i32(game.holdng);
    w.i32(game.igo);
    w.i32(game.iwest);
    w.i32(game.knfloc);
    w.i32(game.limit);
    w.i32(game.loc);
    w.i32(game.newloc);
    w.i32(game.numdie);
    w.i32(game.oldloc);
    w.i32(game.oldlc2);
    w.i32(game.oldobj);
    w.i32(game.saved);
    w.i32(game.tally);
    w.i32(game.thresh);
    w.i32(game.trndex);
    w.i32(game.trnluz);
    w.i32(game.turns);
    // zzword is a NUL-padded char[TOKLEN + 1].
    let mut zzword = [0u8; TOKLEN + 1];
    let len = game.zzword.len().min(TOKLEN);
    zzword[..len].copy_from_slice(&game.zzword.as_bytes()[..len]);
    w.bytes(&zzword);
    w.bytes(&[0, 0]); // padding to align the arrays
    w.i32s(&game.abbrev);
    w.i32s(&game.atloc);
    w.bools_as_i32s(&game.dseen);
    w.i32s(&game.dloc);
    w.i32s(&game.odloc);
    w.i32s(&game.fixed);
    w.i32s(&game.link);
    w.i32s(&game.place);
    w.bools_as_i32s(&game.hinted);
    w.i32s(&game.hintlc);
    w.i32s(&game.prop);
}

/// Read a game written by `write_game`. None if a field holds a value its
/// type cannot represent.
fn read_game(r: &mut Reader) -> Option<Game> {
    let mut game = Game::new();
    game.lcg_x = r.i32();
    game.abbnum = r.i32();
    game.bonus = match r.i32() {
        0 => ScoreBonus::None,
        1 => ScoreBonus::Splatter,
        2 => ScoreBonus::Defeat,
        3 => ScoreBonus::Victory,
        _ => return None,
    };
    game.chloc = r.i32();
    game.chloc2 = r.i32();
    game.clock1 = r.i32();
    game.clock2 = r.i32();
    game.clshnt = r.bool();
    game.closed = r.bool();
    game.closng = r.bool();
    game.lmwarn = r.bool();
    game.novice = r.bool();
    game.panic = r.bool();
    game.wzdark = r.bool();
    game.blooded = r.bool();
    game.conds = r.i32();
    game.detail = r.i32();
    game.dflag = r.i32();
    game.dkill = r.i32();
    game.dtotal = r.i32();
    game.foobar = r.i32();
    game.holdng = r.i32();
    game.igo = r.i32();
    game.iwest = r.i32();
    game.knfloc = r.i32();
    game.limit = r.i32();
    game.loc = r.i32();
    game.newloc = r.i32();
    game.numdie = r.i32();
    game.oldloc = r.i32();
    game.oldlc2 = r.i32();
    game.oldobj = r.i32();
    game.saved = r.i32();
    game.tally = r.i32();
    game.thresh = r.i32();
    game.trndex = r.i32();
    game.trnluz = r.i32();
    game.turns = r.i32();
    let zzword = r.bytes::<{ TOKLEN + 1 }>();
    let len = zzword.iter().position(|&b| b == 0).unwrap_or(zzword.len());
    game.zzword = String::from_utf8_lossy(&zzword[..len]).into_owned();
    r.bytes::<2>(); // padding
    r.i32s(&mut game.abbrev);
    r.i32s(&mut game.atloc);
    r.bools_from_i32s(&mut game.dseen);
    r.i32s(&mut game.dloc);
    r.i32s(&mut game.odloc);
    r.i32s(&mut game.fixed);
    r.i32s(&mut game.link);
    r.i32s(&mut game.place);
    r.bools_from_i32s(&mut game.hinted);
    r.i32s(&mut game.hintlc);
    r.i32s(&mut game.prop);
    Some(game)
}
