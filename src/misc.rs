//! I/O and support routines.

use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal, Write as _};

use super::advent::*;
use super::dungeon::*;

/*  I/O routines (speak, pspeak, rspeak, sspeak, get_input, yes) */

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

/// Print a line to standard output. If nobody is reading any more (as in
/// `advent | head`), end the program quietly instead of panicking.
pub fn print_line(line: &str) {
    if writeln!(io::stdout(), "{line}").is_err() {
        std::process::exit(1);
    }
}

fn vspeak(game: &Game, msg: Option<&str>, blank: bool, args: &[Arg]) {
    let Some(msg) = msg.filter(|m| !m.is_empty()) else {
        return;
    };
    if blank {
        print_line("");
    }
    print_line(&render(game, msg, args));
}

/// Print a message preceded by a blank line. Does nothing for a missing or
/// empty message.
pub fn speak(game: &Game, msg: Option<&str>) {
    vspeak(game, msg, true, &[]);
}

/// Like `speak`, filling the message's specifiers from `args`.
pub fn speak_with(game: &Game, msg: Option<&str>, args: &[Arg]) {
    vspeak(game, msg, true, args);
}

/// Print message `msg`, which has a single `%s`, with `word` in its place.
/// Unlike `rspeak`, no other substitutions are made.
pub fn sspeak(msg: Vocab, word: &str) {
    let template = ARBITRARY_MESSAGES[msg as usize].unwrap_or_default();
    print_line("");
    print_line(&template.replacen("%s", word, 1));
}

/// Print the skip+1st message of the kind `mode` for object `obj`. Prints
/// nothing if there is no such message, which only a doctored save file can
/// bring about.
pub fn pspeak(game: &Game, obj: Obj, mode: SpeakType, blank: bool, skip: i32) {
    pspeak_with(game, obj, mode, blank, skip, &[]);
}

/// Like `pspeak`, filling the message's specifiers from `args`.
pub fn pspeak_with(game: &Game, obj: Obj, mode: SpeakType, blank: bool, skip: i32, args: &[Arg]) {
    let object = &OBJECTS[obj as usize];
    let nth = |msgs: &[Option<&'static str>]| msgs.get(skip as usize).copied().flatten();
    let msg = match mode {
        SpeakType::Touch => object.inventory,
        SpeakType::Look => nth(object.descriptions),
        SpeakType::Hear => nth(object.sounds),
        SpeakType::Study => nth(object.texts),
        SpeakType::Change => nth(object.changes),
    };
    vspeak(game, msg, blank, args);
}

/// Print the i-th "random" message (section 6 of the database).
pub fn rspeak(game: &Game, i: Vocab) {
    vspeak(game, ARBITRARY_MESSAGES[i as usize], true, &[]);
}

/// Like `rspeak`, filling the message's specifiers from `args`.
pub fn rspeak_with(game: &Game, i: Vocab, args: &[Arg]) {
    vspeak(game, ARBITRARY_MESSAGES[i as usize], true, args);
}

/// Read one line from standard input, showing `prompt` first if input is a
/// terminal. The line ending is removed. Returns None at end of input.
pub fn read_line(prompt: &str) -> Option<String> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        print!("{prompt}");
        let _ = io::stdout().flush();
    }
    let mut line = Vec::new();
    match stdin.lock().read_until(b'\n', &mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => {
            if line.last() == Some(&b'\n') {
                line.pop();
                // Windows line endings, so "\r" can't end up in a file name.
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
            }
            Some(String::from_utf8_lossy(&line).into_owned())
        }
    }
}

/// Read a line of input, skipping comment lines that start with '#'. Echoes
/// the line when input is not a terminal (so transcripts read properly) and
/// copies it to the log file if there is one. Returns None at end of input.
pub fn get_input(game: &mut Game) -> Option<String> {
    let prompt = if game.settings.prompt { "> " } else { "" };

    // Print a blank line.
    print_line("");

    let input = loop {
        let line = read_line(prompt)?;
        if !line.starts_with('#') {
            break line;
        }
    };

    if !io::stdin().is_terminal() {
        print_line(&format!("{prompt}{input}"));
    }
    if let Some(logfp) = game.settings.logfp.as_mut() {
        let _ = writeln!(logfp, "{input}");
    }

    Some(input)
}

/// What a yes/no reply means: Some(true) for yes, Some(false) for no, None if
/// it is neither. Any reply whose first word starts with "y" or "n" counts.
fn parse_yes_no(reply: &str) -> Option<bool> {
    let first_word = reply.split_whitespace().next().unwrap_or("");
    match first_word.bytes().next().map(|b| b.to_ascii_lowercase()) {
        Some(b'y') => Some(true),
        Some(b'n') => Some(false),
        _ => None,
    }
}

/// Read one reply and interpret it as yes/no, asking the player to answer
/// properly if it is neither. Exits at end of input.
fn read_yes_no(game: &mut Game) -> Option<bool> {
    // Should be unreachable: input should never run out here.
    let Some(reply) = get_input(game) else {
        exit(0);
    };
    let answer = parse_yes_no(&reply);
    if answer.is_none() {
        rspeak(game, PLEASE_ANSWER);
    }
    answer
}

/// Wait for a yes/no answer, without asking a question first.
pub fn silent_yes(game: &mut Game) -> bool {
    loop {
        if let Some(answer) = read_yes_no(game) {
            return answer;
        }
    }
}

/// Print `question` and wait for a yes/no answer. If yes, print
/// `yes_response` and return true; if no, print `no_response` and return
/// false.
pub fn yes(
    game: &mut Game,
    question: Option<&str>,
    yes_response: Option<&str>,
    no_response: Option<&str>,
) -> bool {
    loop {
        speak(game, question);
        if let Some(answer) = read_yes_no(game) {
            speak(game, if answer { yes_response } else { no_response });
            return answer;
        }
    }
}

/*  Data structure routines */

/// True if `word` matches vocabulary word `vocab`, comparing only the first
/// TOKLEN characters and ignoring case.
fn token_matches(word: &str, vocab: &str) -> bool {
    fn significant(s: &str) -> &[u8] {
        &s.as_bytes()[..s.len().min(TOKLEN)]
    }
    significant(word).eq_ignore_ascii_case(significant(vocab))
}

/// Return the index of the first entry in `table` whose word list (as given
/// by `words_of`) contains `word`.
fn find_word<T>(table: &[T], words_of: fn(&T) -> &[&str], word: &str) -> Option<usize> {
    table
        .iter()
        .position(|entry| words_of(entry).iter().any(|w| token_matches(word, w)))
}

/// In oldstyle mode, single letters in IGNORE are not abbreviations for
/// motions or actions.
fn ignored_abbreviation(game: &Game, word: &str) -> bool {
    game.settings.oldstyle && word.len() == 1 && IGNORE.contains(word)
}

/// Return the first motion number that has `word` as one of its words.
fn get_motion_vocab_id(game: &Game, word: &str) -> Option<Vocab> {
    if ignored_abbreviation(game, word) {
        return None;
    }
    find_word(&MOTIONS, |m| m.words, word).map(|i| i as Vocab)
}

/// Return the first object number that has `word` as one of its words.
fn get_object_vocab_id(word: &str) -> Option<Obj> {
    find_word(&OBJECTS, |o| o.words, word).map(|i| i as Obj)
}

/// Return the first action number that has `word` as one of its words.
fn get_action_vocab_id(game: &Game, word: &str) -> Option<Verb> {
    if ignored_abbreviation(game, word) {
        return None;
    }
    find_word(&ACTIONS, |a| a.words, word).map(|i| i as Verb)
}

/// True if `word` is an optionally negative decimal integer.
fn is_valid_int(word: &str) -> bool {
    let digits = word.strip_prefix('-').unwrap_or(word);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Look `word` up in the vocabularies, in order of precedence.
fn get_vocab_metadata(game: &Game, word: &str) -> (Vocab, WordType) {
    if word.is_empty() {
        return (WORD_EMPTY, WordType::NoWordType);
    }
    if let Some(id) = get_motion_vocab_id(game, word) {
        return (id, WordType::Motion);
    }
    if let Some(id) = get_object_vocab_id(word) {
        return (id, WordType::Object);
    }
    if let Some(id) = get_action_vocab_id(game, word) {
        return (id, WordType::Action);
    }
    // Check for the reservoir magic word.
    if word.eq_ignore_ascii_case(&game.zzword) {
        return (PART, WordType::Action);
    }
    // Check words that are actually numbers.
    if is_valid_int(word) {
        return (WORD_EMPTY, WordType::Numeric);
    }
    (WORD_NOT_FOUND, WordType::NoWordType)
}

/// Shorten `s` to at most `len` bytes, backing off to a character boundary.
fn truncate_bytes(s: &mut String, mut len: usize) {
    if len < s.len() {
        while !s.is_char_boundary(len) {
            len -= 1;
        }
        s.truncate(len);
    }
}

/// Split `raw` into (at most) two words and look them up. Be careful about
/// modifying this: we do not want to nuke the speech part or ID from the
/// previous turn.
fn tokenize(game: &Game, raw: &str, cmd: &mut Command) {
    let mut words = raw.split_whitespace();
    for word in &mut cmd.word {
        word.raw = words.next().unwrap_or("").to_string();
    }

    // (ESR) In oldstyle mode, simulate the uppercasing and truncating effect
    // on raw tokens of packing them into sixbit characters, 5 to a 32-bit
    // word. This is something the FORTRAN version did because archaic
    // FORTRAN had no string types. Don Wood's mechanical translation of 2.5
    // to C retained the packing and thus this misfeature.
    //
    // It's philosophically questionable whether this is the right thing to
    // do even in oldstyle mode. On one hand, the text mangling was not
    // authorial intent, but a result of limitations in their tools. On the
    // other, not simulating this misbehavior goes against the goal of making
    // oldstyle as accurate as possible an emulation of the original UI.
    if game.settings.oldstyle {
        for word in &mut cmd.word {
            truncate_bytes(&mut word.raw, TOKLEN + TOKLEN);
            word.raw.make_ascii_uppercase();
        }
    }

    // Populate the command with parsed vocabulary metadata.
    for word in &mut cmd.word {
        (word.id, word.kind) = get_vocab_metadata(game, &word.raw);
    }
    cmd.state = CommandState::Tokenized;
}

/// Get user input on stdin, parse and map to command. Returns false at end
/// of input.
pub fn get_command_input(game: &mut Game, command: &mut Command) -> bool {
    let mut input = loop {
        let Some(input) = get_input(game) else {
            return false;
        };
        let word_count = input
            .split([' ', '\t'])
            .filter(|word| !word.is_empty())
            .count();
        if word_count > 2 {
            rspeak(game, TWO_WORDS);
            continue;
        }
        if !input.is_empty() {
            break input;
        }
    };

    truncate_bytes(&mut input, LINESIZE - 1);
    tokenize(game, &input, command);
    command.state = CommandState::Given;
    true
}

/// Reset the state of the command to empty.
pub fn clear_command(game: &mut Game, cmd: &mut Command) {
    cmd.verb = ACT_NULL;
    cmd.part = SpeechPart::Unknown;
    game.oldobj = cmd.obj;
    cmd.obj = NO_OBJECT;
    cmd.state = CommandState::Empty;
}

/// Juggle an object by picking it up and putting it down again, the purpose
/// being to get the object to the front of the chain of things at its
/// location.
pub fn juggle(game: &mut Game, object: Obj) {
    let place = game.place[object as usize];
    let fixed = game.fixed[object as usize];
    move_object(game, object, place);
    move_object(game, object + NOBJECTS, fixed);
}

/// Place any object anywhere by picking it up and dropping it. May already
/// be toting, in which case the carry is a no-op. Mustn't pick up objects
/// which are not at any location, since carry wants to remove objects from
/// game.atloc chains.
pub fn move_object(game: &mut Game, object: Obj, where_: Loc) {
    let from = if object > NOBJECTS {
        game.fixed[(object - NOBJECTS) as usize]
    } else {
        game.place[object as usize]
    };
    // (ESR) Used to check for !SPECIAL(from). I *think* that was wrong...
    if from != LOC_NOWHERE && from != CARRIED {
        carry(game, object, from);
    }
    drop(game, object, where_);
}

/// Get rid of an object by putting it in LOC_NOWHERE.
pub fn destroy(game: &mut Game, object: Obj) {
    move_object(game, object, LOC_NOWHERE);
}

/// The same as move_object(), except it returns a value used to set up the
/// negated game.prop values for the repository objects.
///
/// The result is the state of object `pval` mapped to a negative range,
/// where the object cannot be picked up but the value can be recovered
/// later (avoiding -1, which has its own meaning). Note that, as in the
/// original, `pval` is used as an object number here.
pub fn put(game: &mut Game, object: Obj, where_: Loc, pval: i32) -> i32 {
    move_object(game, object, where_);
    -1 - game.prop[pval as usize]
}

/// Start toting an object, removing it from the list of things at its
/// former location. Increment holdng unless it was already being toted. If
/// object > NOBJECTS (moving "fixed" second location), don't change
/// game.place or game.holdng.
pub fn carry(game: &mut Game, object: Obj, where_: Loc) {
    if object <= NOBJECTS {
        if game.place[object as usize] == CARRIED {
            return;
        }
        game.place[object as usize] = CARRIED;

        if object != BIRD {
            game.holdng += 1;
        }
    }
    // Unlink the object from the chain of things at `where_`.
    let next = game.link[object as usize];
    if game.atloc[where_ as usize] == object {
        game.atloc[where_ as usize] = next;
        return;
    }
    let mut prev = game.atloc[where_ as usize];
    while game.link[prev as usize] != object {
        // Not in the chain at all; only a doctored save file does this.
        if prev == NO_OBJECT {
            return;
        }
        prev = game.link[prev as usize];
    }
    game.link[prev as usize] = next;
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

/// Return the index of the first dwarf at the given location, zero if no
/// dwarf is there (or if dwarves are not active yet), -1 if all dwarves are
/// dead. Ignore the pirate (6th dwarf).
pub fn atdwrf(game: &Game, where_: Loc) -> i32 {
    if game.dflag < 2 {
        return 0;
    }
    let dwarves = &game.dloc[1..NDWARVES];
    if let Some(i) = dwarves.iter().position(|&dloc| dloc == where_) {
        return i as i32 + 1;
    }
    if dwarves.iter().all(|&dloc| dloc == 0) {
        -1
    } else {
        0
    }
}

/*  Utility routines (set_seed, get_next_lcg_value, randrange) */

/// Set the LCG seed, then generate the Z'ZZZ word from it.
pub fn set_seed(game: &mut Game, seedval: i32) {
    game.lcg_x = i64::from(seedval).rem_euclid(LCG_M) as i32;
    let mut zzword: String = (0..TOKLEN)
        .map(|_| char::from(b'A' + randrange(game, 26) as u8))
        .collect();
    // Force the second character to an apostrophe.
    zzword.replace_range(1..2, "'");
    game.zzword = zzword;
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

/// True `n`% of the time (n an integer from 0 to 100).
pub fn pct(game: &mut Game, n: i32) -> bool {
    randrange(game, 100) < n
}

/// Report an internal error and exit.
pub fn bug(num: BugType) -> ! {
    eprintln!("Fatal error {}, {}.", num as i32, num.name());
    exit(1)
}

/// Change an object's state and print the message for the change. The
/// object must have a change-message list for this to be useful; only some
/// do.
pub fn state_change(game: &mut Game, obj: Obj, state: i32) {
    game.prop[obj as usize] = state;
    pspeak(game, obj, SpeakType::Change, true, state);
}
