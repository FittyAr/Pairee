//! Thin binary entry: the application lives in the `pairee` library crate.

use std::io::Write;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    match pairee::run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // Not `main() -> Result`: std prints that error with
            // `eprintln!`, which panics when stderr is gone (the terminal
            // window was closed), turning an exit into a crash.
            let _ = writeln!(std::io::stderr(), "Error: {e:?}");
            ExitCode::FAILURE
        }
    }
}
