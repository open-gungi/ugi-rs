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
