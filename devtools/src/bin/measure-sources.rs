//! Part of `pnpm perf sources` (task R.15.1).
//!   `measure-sources time`: the mean and longest time of one tick per source,
//!   alone, one `name<TAB>mean µs<TAB>longest µs` per line.
//!   `measure-sources hold <seconds> [source...]`: samples only those sources
//!   once a second, so that `perf.mjs` can read the process's memory and CPU.
#![forbid(unsafe_code)]

#[cfg(windows)]
const RUNS: u64 = 600;

#[cfg(windows)]
fn print_cost(label: &str, names: &[String]) {
    if let Some((mean, longest)) = devtools::sources::tick_cost(names, RUNS) {
        let us = |d: std::time::Duration| d.as_secs_f64() * 1e6;
        println!("{label}\t{:.1}\t{:.1}", us(mean), us(longest));
    }
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    use std::time::Duration;

    use devtools::sources::{NAMES, Probe};

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("time") => {
            for name in NAMES {
                let one = [name.to_owned()];
                print_cost(name, &one);
            }
            let all: Vec<String> = NAMES.iter().map(|n| (*n).to_owned()).collect();
            print_cost("all together", &all);
            ExitCode::SUCCESS
        }
        Some("hold") => {
            let seconds = args.get(1).and_then(|s| s.parse::<u64>().ok());
            let (Some(seconds), Some(names)) = (seconds, args.get(2..)) else {
                return ExitCode::FAILURE;
            };
            let Some(mut probe) = Probe::new(names) else {
                eprintln!("unknown source");
                return ExitCode::FAILURE;
            };
            for _ in 0..seconds {
                probe.sample(0); // real seconds pass here
                std::thread::sleep(Duration::from_secs(1));
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: measure-sources time | hold <seconds> [source...]");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() {}
