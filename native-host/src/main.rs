//! `native-host.exe`: started by the browser for each extension connection.
//! Its first argument is the caller's origin (`chrome-extension://<ID>/`),
//! which picks the prod or dev pipe (§7.1); any other caller is refused.
#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use std::time::Duration;

    use tracker_browser::host::Flavour;
    use tracker_browser::host::current_user_sid;

    let origin = std::env::args().nth(1).unwrap_or_default();
    let Some(flavour) = Flavour::from_origin(&origin) else {
        // stderr ends up in the browser's log at most; no origin text.
        eprintln!("native-host: unknown caller");
        return ExitCode::from(2);
    };
    let sid = match current_user_sid() {
        Ok(sid) => sid,
        Err(e) => {
            eprintln!("native-host: cannot read the user SID: {e}");
            return ExitCode::from(1);
        }
    };
    native_host::run(
        std::io::stdin().lock(),
        std::io::stdout(),
        flavour.pipe_name(&sid),
        Duration::from_secs(5),
    );
    // Returning from main ends the process, including the pipe thread.
    ExitCode::SUCCESS
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("native-host: Windows only");
    ExitCode::from(1)
}
