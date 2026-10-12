//! TRANSITIONAL: C-ABI entry points for the routines in `misc.rs`, for
//! `main.rs` and `actions.rs` until they are converted. Each shim borrows the
//! game from `globals::game`, translates C arguments (including printf-style
//! varargs, whose types are read from the message's own specifiers) into
//! Rust ones, and calls the safe version. Deleted along with `globals.rs`.

use std::ffi::{c_char, c_int, c_uint, CStr, VaListImpl};
use std::ptr::addr_of_mut;

use super::advent::*;
use super::dungeon_bridge::*;
use super::actions;
use super::globals;
use super::misc::{self, bug, Arg};

/// The C layout of `CommandWord`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct command_word_t {
    pub raw: [c_char; LINESIZE],
    pub id: Vocab,
    pub type_0: c_uint,
}

/// The C layout of `Command`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct command_t {
    pub part: c_uint,
    pub word: [command_word_t; 2],
    pub verb: Verb,
    pub obj: Obj,
    pub state: c_uint,
}

/// The game, as seen by unconverted code.
///
/// SAFETY: callers must not hold another reference to `globals::game`
/// while the result is alive. Every shim takes it once, at the start, and
/// the unconverted callers hold no references across calls.
unsafe fn game() -> &'static mut Game {
    &mut *addr_of_mut!(globals::game)
}

/// SAFETY: `p` must be null or point to a NUL-terminated string.
unsafe fn c_str(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned())
}

enum OwnedArg {
    Int(i32),
    Str(String),
}

/// Pull the arguments for the `%d` and `%s` specifiers in `msg` off a C
/// argument list, in the same way `misc::render` consumes them.
///
/// SAFETY: the caller must have passed an int for each `%d` and a
/// NUL-terminated string for each `%s`.
unsafe fn take_args(msg: Option<&str>, ap: &mut VaListImpl<'_>) -> Vec<OwnedArg> {
    let mut args = Vec::new();
    let bytes = msg.unwrap_or("").as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            i += 1;
            continue;
        }
        match bytes.get(i + 1) {
            Some(b'd') => args.push(OwnedArg::Int(ap.arg::<c_int>())),
            Some(b's') => {
                let s = c_str(ap.arg::<*const c_char>()).unwrap_or_default();
                args.push(OwnedArg::Str(s));
            }
            _ => {}
        }
        i += 2;
    }
    args
}

fn borrow_args(args: &[OwnedArg]) -> Vec<Arg<'_>> {
    args.iter()
        .map(|a| match a {
            OwnedArg::Int(n) => Arg::Int(*n),
            OwnedArg::Str(s) => Arg::Str(s),
        })
        .collect()
}

#[no_mangle]
pub unsafe extern "C" fn speak(msg: *const c_char, mut args: ...) {
    let msg = c_str(msg);
    let owned = take_args(msg.as_deref(), &mut args);
    misc::speak_with(game(), msg.as_deref(), &borrow_args(&owned));
}

#[no_mangle]
pub unsafe extern "C" fn sspeak(msg: c_int, mut args: ...) {
    let word = c_str(args.arg::<*const c_char>()).unwrap_or_default();
    misc::sspeak(msg, &word);
}

#[no_mangle]
pub unsafe extern "C" fn pspeak(msg: Vocab, mode: c_uint, blank: bool, skip: c_int, mut args: ...) {
    let mode = match mode {
        0 => SpeakType::Touch,
        1 => SpeakType::Look,
        2 => SpeakType::Hear,
        3 => SpeakType::Study,
        _ => SpeakType::Change,
    };
    let object = &OBJECTS[msg as usize];
    let template = match mode {
        SpeakType::Touch => object.inventory,
        SpeakType::Look => object.descriptions[skip as usize],
        SpeakType::Hear => object.sounds[skip as usize],
        SpeakType::Study => object.texts[skip as usize],
        SpeakType::Change => object.changes[skip as usize],
    };
    let owned = take_args(template, &mut args);
    misc::pspeak_with(game(), msg, mode, blank, skip, &borrow_args(&owned));
}

#[no_mangle]
pub unsafe extern "C" fn rspeak(i: Vocab, mut args: ...) {
    let owned = take_args(ARBITRARY_MESSAGES[i as usize], &mut args);
    misc::rspeak_with(game(), i, &borrow_args(&owned));
}

#[no_mangle]
pub unsafe extern "C" fn silent_yes() -> bool {
    misc::silent_yes(game())
}

#[no_mangle]
pub unsafe extern "C" fn yes(
    question: *const c_char,
    yes_response: *const c_char,
    no_response: *const c_char,
) -> bool {
    let (q, y, n) = (c_str(question), c_str(yes_response), c_str(no_response));
    misc::yes(game(), q.as_deref(), y.as_deref(), n.as_deref())
}

fn word_to_rust(c: &command_word_t) -> CommandWord {
    // SAFETY: raw always holds a NUL-terminated string.
    let raw = unsafe { CStr::from_ptr(c.raw.as_ptr()) };
    CommandWord {
        raw: raw.to_string_lossy().into_owned(),
        id: c.id,
        kind: match c.type_0 {
            1 => WordType::Motion,
            2 => WordType::Object,
            3 => WordType::Action,
            4 => WordType::Numeric,
            _ => WordType::NoWordType,
        },
    }
}

fn word_from_rust(r: &CommandWord, c: &mut command_word_t) {
    let bytes = &r.raw.as_bytes()[..r.raw.len().min(LINESIZE - 1)];
    c.raw = [0; LINESIZE];
    for (dst, &src) in c.raw.iter_mut().zip(bytes) {
        *dst = src as c_char;
    }
    c.id = r.id;
    c.type_0 = r.kind as c_uint;
}

pub fn command_to_rust(c: &command_t) -> Command {
    Command {
        part: match c.part {
            1 => SpeechPart::Intransitive,
            2 => SpeechPart::Transitive,
            _ => SpeechPart::Unknown,
        },
        word: [word_to_rust(&c.word[0]), word_to_rust(&c.word[1])],
        verb: c.verb,
        obj: c.obj,
        state: match c.state {
            1 => CommandState::Raw,
            2 => CommandState::Tokenized,
            3 => CommandState::Given,
            4 => CommandState::Preprocessed,
            5 => CommandState::Processing,
            6 => CommandState::Executed,
            _ => CommandState::Empty,
        },
    }
}

pub fn command_from_rust(r: &Command, c: &mut command_t) {
    c.part = r.part as c_uint;
    word_from_rust(&r.word[0], &mut c.word[0]);
    word_from_rust(&r.word[1], &mut c.word[1]);
    c.verb = r.verb;
    c.obj = r.obj;
    c.state = r.state as c_uint;
}

#[no_mangle]
pub unsafe extern "C" fn get_command_input(command: *mut command_t) -> bool {
    let mut cmd = command_to_rust(&*command);
    let ok = misc::get_command_input(game(), &mut cmd);
    command_from_rust(&cmd, &mut *command);
    ok
}

#[no_mangle]
pub unsafe extern "C" fn clear_command(command: *mut command_t) {
    let mut cmd = command_to_rust(&*command);
    misc::clear_command(game(), &mut cmd);
    command_from_rust(&cmd, &mut *command);
}

#[no_mangle]
pub unsafe extern "C" fn juggle(object: Obj) {
    misc::juggle(game(), object);
}

#[export_name = "move"]
pub unsafe extern "C" fn move_shim(object: Obj, where_: Loc) {
    misc::move_object(game(), object, where_);
}

#[no_mangle]
pub unsafe extern "C" fn put(object: Obj, where_: Loc, pval: c_int) -> Loc {
    misc::put(game(), object, where_, pval)
}

#[no_mangle]
pub unsafe extern "C" fn carry(object: Obj, where_: Loc) {
    misc::carry(game(), object, where_);
}

#[no_mangle]
pub unsafe extern "C" fn atdwrf(where_: Loc) -> c_int {
    misc::atdwrf(game(), where_)
}

#[no_mangle]
pub extern "C" fn tstbit(mask: c_int, bit: c_int) -> bool {
    mask & (1 << bit) != 0
}

#[export_name = "bug"]
pub unsafe extern "C" fn bug_shim(num: c_uint, error_string: *const c_char) -> ! {
    let name = c_str(error_string).unwrap_or_default();
    eprintln!("Fatal error {num}, {name}.");
    exit(1)
}

#[no_mangle]
pub unsafe extern "C" fn state_change(obj: Obj, state: c_int) {
    misc::state_change(game(), obj, state);
}

/// Run the unconverted `actions::action` on the caller's game.
///
/// The legacy code works on `globals::game`, so the caller's game is moved
/// into the static for the duration of the call and moved back afterwards.
/// No reference to the static is held across the call.
pub fn action(game: &mut Game, command: &Command) -> PhaseCode {
    let blank_word = command_word_t {
        raw: [0; LINESIZE],
        id: 0,
        type_0: 0,
    };
    let mut c = command_t {
        part: 0,
        word: [blank_word; 2],
        verb: 0,
        obj: 0,
        state: 0,
    };
    command_from_rust(command, &mut c);

    // SAFETY: nothing else references the static between calls; `game` is
    // a unique reference, so the swaps cannot overlap it.
    let code = unsafe {
        let stat = addr_of_mut!(globals::game);
        std::ptr::swap(game, stat);
        let code = actions::action(c);
        std::ptr::swap(game, stat);
        code
    };
    match code {
        0 => PhaseCode::Terminate,
        1 => PhaseCode::Move,
        2 => PhaseCode::Top,
        3 => PhaseCode::ClearObj,
        4 => PhaseCode::CheckHint,
        5 => PhaseCode::Word2,
        6 => PhaseCode::Unknown,
        7 => PhaseCode::DwarfWake,
        _ => bug(BugType::ActionReturnedPhaseCodeBeyondEndOfSwitch),
    }
}
