//! Plays every recorded game in `tests/games` and compares the output with
//! Open Adventure 1.9's expected transcript, byte for byte.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use advent_rs::advent::Game;
use advent_rs::init::initialise;
use advent_rs::saveresume::savefile;

/// Run the game in `dir`, feeding it `input`.
fn play(dir: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_advent"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_vec();
    // The game may well end before it has read everything.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    output
}

/// Write a doctored save file, as the original's `cheat` program does.
fn cheat(path: &Path, version: Option<i32>, change: impl Fn(&mut Game)) {
    let mut game = Game::new();
    initialise(&mut game);
    game.saved = 1;
    change(&mut game);
    savefile(&game, &mut File::create(path).unwrap(), version).unwrap();
}

/// A fresh directory for a test to play in.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn recorded_games() {
    let games = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/games");
    let dir = scratch("recorded_games");
    cheat(&dir.join("cheat_numdie.adv"), None, |g| g.numdie = -900);
    cheat(&dir.join("cheat_numdie1000.adv"), None, |g| {
        g.numdie = -1000
    });
    cheat(&dir.join("resume_badversion.adv"), Some(-1337), |_| {});

    let mut logs = Vec::new();
    for entry in fs::read_dir(&games).unwrap() {
        let path = entry.unwrap().path();
        match path.extension().and_then(|e| e.to_str()) {
            Some("log") => logs.push(path),
            Some("adv") => {
                fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap();
            }
            _ => {}
        }
    }
    logs.sort();
    assert_eq!(logs.len(), 93);

    let mut failed = Vec::new();
    for log in &logs {
        let input = fs::read(log).unwrap();
        let text = String::from_utf8_lossy(&input);
        let options = text.lines().find_map(|line| line.split_once("#options:"));
        let args: Vec<&str> = options.map_or(vec![], |(_, o)| o.split_whitespace().collect());
        let output = play(&dir, &args, &input);
        let actual = [output.stdout, output.stderr].concat();
        if !output.status.success() || actual != fs::read(log.with_extension("chk")).unwrap() {
            failed.push(log.file_stem().unwrap().to_owned());
        }
    }
    assert!(failed.is_empty(), "games that differ: {failed:?}");
}

/// Below the grate, the only object is the far end of the grate, which used to index past the object tables.
#[test]
fn bare_take_at_far_end_of_object() {
    let dir = scratch("bare_take");
    let input = b"n\nseed 1\nin\ntake keys\nout\ns\ns\ns\nunlock grate\nd\ntake\n";
    let output = play(&dir, &[], input);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("> take\n\nYou can't be serious!"), "{text}");
}

#[test]
fn huge_waste() {
    let dir = scratch("huge_waste");
    let input = b"n\nin\ntake lamp\non\nwaste 2147483647\nwaste 2147483647\nlook\nwaste -2147483648\nlook\n";
    assert!(play(&dir, &[], input).status.success());
}

#[test]
fn damaged_saves_are_survivable() {
    let dir = scratch("damaged_saves");
    let games = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/games");
    let good = fs::read(games.join("saveresume.adv")).unwrap();
    // Overwrite each 32-bit field in turn with an extreme value.
    for (i, value) in (16..good.len())
        .step_by(4)
        .zip([i32::MIN, i32::MAX, -2, 70].iter().cycle())
    {
        let mut bad = good.clone();
        bad[i..i + 4].copy_from_slice(&value.to_le_bytes());
        fs::write(dir.join("bad.adv"), &bad).unwrap();
        let input = b"look\ninven\ntake\ndrop all\nn\ns\nlisten\nread\nxyzzy\ny\nscore\n";
        let output = play(&dir, &["-r", "bad.adv"], input);
        assert!(output.status.success(), "field at byte {i} set to {value}");
    }
}
