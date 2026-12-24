# advent_rs

Colossal Cave Adventure in safe Rust.

This is a port of [Open Adventure](https://gitlab.com/esr/open-adventure) 1.9,
Eric S. Raymond's C version of the 430-point Adventure 2.5 by Will Crowther
and Don Woods. The code was first translated with
[c2rust](https://github.com/immunant/c2rust), then rewritten one file at a time
with the help of AI tools. That took it from about 25,300 lines of unsafe Rust
to about 17,600 lines with no `unsafe`. Most of what remains is the dungeon
data in `src/dungeon.rs`.

## Playing

You need [Rust](https://rustup.rs) 1.74 or later. There are no other
dependencies.

```
cargo run --release
```

Type one- or two-word commands such as `enter building`, `take lamp`, `north`
or `inventory`. `save` and `resume` keep a game for later, and `quit` ends it.

| Option    | Effect                                          |
|-----------|-------------------------------------------------|
| `-l FILE` | log your commands to a file                     |
| `-r FILE` | resume from a saved game                        |
| `-o`      | old style: no prompt, words cut and capitalised |

To pass options through Cargo, put them after `--`:
`cargo run --release -- -r mygame`.

## Testing

```
cargo test
```

This replays Open Adventure's 93 recorded games and compares the output with
the original transcripts byte for byte. It also covers damaged save files and
crashes that have been fixed.

## Differences from the C version

- Taking an unnamed object (`take`) next to the far end of a two-place object,
  such as the underside of the grate, reads outside an array in C. Here it is
  handled properly.
- Damaged save files are checked more strictly. As in C, a file that fails the
  check is ignored without a message.
- There is no command-line history or arrow-key editing.

Save files can be exchanged with the C version on 64-bit x86. Odd behaviour
that comes from the original game has been kept.

## License

BSD 2-clause, the same as Open Adventure. See [COPYING](COPYING).
