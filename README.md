# ugi-client

A Rust library for programs that use Gungi engines. It speaks the
[Universal Gungi Interface](https://github.com/open-gungi/ugi/blob/main/ugi.md) (UGI): it starts an
engine, asks it for moves, and stops it.

This is version 0.1, a draft like the protocol itself. Anything may still change.

## Adding it

The crate is not published yet. With a copy of [its repository](https://github.com/open-gungi/ugi-rs)
beside your own:

```toml
[dependencies]
ugi-client = { path = "../ugi-rs" }
```

It needs Rust 1.85 or later, and brings `serde` and `serde_json` with it.

## An example

```rust
use std::io;
use std::num::NonZeroU64;
use std::process::Command;
use std::time::Duration;

use ugi_client::Session;
use ugi_client::types::{ClientInfo, Format, Limits, Position, Rules, SearchParams};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let Some(engine) = args.next() else {
        println!("usage: ask <engine> [its arguments]");
        return Ok(());
    };
    let mut command = Command::new(engine);
    command.args(args);

    // What the engine writes to its standard error is passed on.
    let session = Session::start(command, ClientInfo::new("Example"), io::stderr())
        .wait_timeout(Duration::from_secs(60))?;
    println!("{} is ready", session.info().engine.name);

    let search = session.search(&SearchParams::new(
        Rules::new(Format::Advanced, "ligungi-0.26"),
        Position::new(["M*e1", "M*e9"]),
        Limits {
            time_ms: NonZeroU64::new(2000),
            ..Limits::default()
        },
    ));
    for progress in search.progress() {
        for line in progress.lines.into_iter().flatten() {
            println!("it expects {}", line.moves.join(" "));
        }
    }
    println!("it plays {}", search.wait()?.move_);

    session.close().wait()?;
    Ok(())
}
```

`cargo run --example ask -- path/to/engine` runs it.

## What to know

- **Calls.** Every method of a session sends its message and returns at once. What it gives has
  `wait()`, `wait_timeout()` and `is_finished()`.
- **Threads.** There is no async runtime in it. A session has four threads of its own, and any number
  of the program's threads can use it at the same time.
- **Time limits.** The limit of `wait_timeout()` counts from there, not from the call. When it passes,
  the call fails with `Error::Timeout`, a search is stopped, and the session goes on. A loop over the
  progress of a search has no limit; to give it one, run the loop in one thread and wait in another.
- **Errors.** An error that the engine answers with fails that call alone. An engine that breaks the
  protocol or ends takes the session with it, and every call then fails with the same error. An
  engine has ended when its process has, also if a program that it started still holds its pipes.
- **What the program sends.** The library does not know the rules of Gungi, only the schema of the
  protocol. Params that do not fit it are not sent: the call fails with `Error::Invalid`, which says
  what is wrong, and the session goes on. This is an error and not a panic because limits, options
  and positions often come from a user. The types rule out most of it; what is left is, for example,
  `Limits` without a limit.
- **Letting go.** Dropping a `Search` that still runs stops it. Dropping a `Session` ends the engine,
  and waits for that: two seconds at most, then the engine is killed. Only the engine itself is, not
  what it may have started. `close()` does the same, and gives the exit status of the engine, or
  nothing if it had to be killed. Without a session, that is while the engine still starts, nobody
  waits: if `wait_timeout()` fails there and the program then ends at once, an engine that ignores the
  end of its input is left behind.
- **Standard error.** What the engine writes there goes to a `Write` of the program. If that returns
  an error or panics, it is dropped and gets nothing more; the session goes on, and the rest of the
  text is thrown away.
- **Starting.** The engine is started from a `std::process::Command`, never through a shell. Its
  directory, its environment and, on Windows, its flags can be set there: `CREATE_NO_WINDOW` keeps an
  engine of a graphical program from opening a console. Batch files are refused on Windows, since only
  a shell can run them.

## What is tested where

| | |
|---|---|
| `tests/shared` | The conversations and values that all client libraries of UGI share (`spec/client`), over streams in memory, and what is particular to this one. |
| `tests/programs` | Engines that are programs of their own: how they start, crash, hang, flood and end. |
| Examples in the documentation | The one above and those of the types run as tests. |

All of it runs on Linux, macOS and Windows with GitHub Actions, with the current Rust and with 1.85.
The library has almost no code of its own for any system, and leaves starting, quoting arguments,
pipes and killing to the standard library.

## For contributors

`cargo test`, `cargo clippy --all-targets` and `cargo fmt` are all that is needed. `cargo test`
builds the engine of the tests too; to run `tests/programs` alone, `cargo build --examples` first.

With Nix, `nix develop` has all the tools, `nix fmt` formats, and `nix flake check` runs everything:
the tests with both versions of Rust, formatting, clippy, the documentation, whether the generated
types are fresh, and whether `spec/` is unchanged.

`spec/` is a copy of the protocol and never edited here. The types in `src/generated` are made of
`spec/ugi.types.schema.json` by `nix run .#generate`, or by `tools/generate.sh` with `jq`, `rustfmt`
and cargo-typify 0.6.2 installed. They are made with cargo-typify and not with quicktype because
quicktype's do not compile (its struct `Option` hides the one of the standard library) and write
`4` as `4.0`; the schema is prepared a little first (`tools/prepare.jq`), for names and explanations
(`tools/docs.json`), and so that no crate for regular expressions is needed.

## License

[MIT](https://github.com/open-gungi/ugi-rs/blob/main/LICENSE)
