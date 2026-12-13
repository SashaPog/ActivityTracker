//! Part of `pnpm perf`: how long one tick of the collector and of the Win32
//! sampler takes, one `name<TAB>µs` per line.
#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::time::Duration;

use devtools::tick;

const RUNS: usize = 15;

fn print_median(name: &str, mut times: Vec<Duration>) {
    times.sort();
    if let Some(t) = times.get(times.len() / 2) {
        println!("{name}\t{:.2}", t.as_secs_f64() * 1e6);
    }
}

fn main() -> ExitCode {
    let days = (0..RUNS).map(|_| tick::collector_tick()).collect();
    match days {
        Ok(days) => print_median("collector tick", days),
        Err(e) => {
            eprintln!("Failed: {e}");
            return ExitCode::FAILURE;
        }
    }
    #[cfg(windows)]
    print_median("Win32 sample", tick::samples(500));
    ExitCode::SUCCESS
}
